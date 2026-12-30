//! Local inter-process communication (NDJSON over Windows named pipe / Unix socket).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};
use crate::models::{
    DashboardTab, PetReaction, PomodoroCommand, PreviewKind, SoundCue, ToggleHotkey,
};
use crate::pomodoro::PomodoroPhase;

/// Maximum allowed NDJSON frame size in bytes (16 KB per `docs/TRD.md`).
pub const MAX_MESSAGE_BYTES: usize = 16_384;

/// Default local IPC endpoint path for `dexlet-overlay`.
#[cfg(windows)]
pub const DEFAULT_PIPE_NAME: &str = r"\\.\pipe\dexlet-ipc";

/// Default local IPC endpoint path for `dexlet-overlay`.
#[cfg(not(windows))]
pub const DEFAULT_PIPE_NAME: &str = "/tmp/dexlet-ipc.sock";

/// Dedicated local IPC endpoint path for `dexlet-ui` (avoids collision with overlay).
#[cfg(windows)]
pub const UI_PIPE_NAME: &str = r"\\.\pipe\dexlet-ui-ipc";

/// Dedicated local IPC endpoint path for `dexlet-ui` (avoids collision with overlay).
#[cfg(not(windows))]
pub const UI_PIPE_NAME: &str = "/tmp/dexlet-ui-ipc.sock";

/// Messages exchanged between `dexlet-overlay` and `dexlet-ui`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum IpcMessage {
    /// Request the dashboard to focus a specific tab.
    FocusTab { tab: DashboardTab },
    /// Trigger a transient mascot reaction on the overlay.
    TriggerReaction { reaction: PetReaction },
    /// Synchronize Pomodoro state from the overlay (owner) to the popover.
    PomodoroSync {
        phase: PomodoroPhase,
        remaining_secs: u64,
        is_running: bool,
        completed_blocks: u32,
    },
    /// Ask the resident overlay to control the Focus timer.
    PomodoroCommand { command: PomodoroCommand },
    /// Wake the mascot from `Sleep` mode.
    WakePet,
    /// Open (or re-anchor) the pet-attached glass popover on `tab`.
    /// `dx`/`dy` are the popover top-left offsets in logical pixels from the
    /// top-left of the pet monitor's work area; `work_w`/`work_h` identify the
    /// monitor in logical pixels so mixed-DPI layouts pick the right screen.
    OpenPopover {
        tab: DashboardTab,
        dx: i32,
        dy: i32,
        work_w: i32,
        work_h: i32,
    },
    /// Ask the popover to collapse gracefully back into the pet.
    ClosePopover,
    /// Settings or pet identity changed on disk; reload live.
    SettingsUpdated,
    /// First-run onboarding popover: ask for the pet's name.
    OpenOnboarding {
        dx: i32,
        dy: i32,
        work_w: i32,
        work_h: i32,
    },
    /// Ask the popover to start, pause, or resume Focus.
    TogglePomodoro,
    /// Report whether the global show/hide hotkey is registered.
    HotkeyStatus {
        preset: ToggleHotkey,
        registered: bool,
    },
    /// Reminders changed in SQLite; re-evaluate immediately.
    RemindersUpdated,
    /// Run a live animation/toast preview on the pet.
    TriggerPreview { preview: PreviewKind },
    /// Play a synthesized micro-sound cue inside `dexlet-overlay`.
    PlaySound { cue: SoundCue },
    /// Lightweight liveness probe.
    Ping,
}

/// Encode an [`IpcMessage`] as newline-delimited UTF-8 JSON.
pub fn encode_message(msg: &IpcMessage) -> CoreResult<Vec<u8>> {
    let mut bytes = serde_json::to_vec(msg)?;
    bytes.push(b'\n');
    if bytes.len() > MAX_MESSAGE_BYTES {
        return Err(CoreError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!(
                "IPC message size {} exceeds max {} bytes",
                bytes.len(),
                MAX_MESSAGE_BYTES
            ),
        )));
    }
    Ok(bytes)
}

/// Decode a single newline-delimited UTF-8 JSON frame into an [`IpcMessage`].
pub fn decode_message(line: &str) -> CoreResult<IpcMessage> {
    if line.len() > MAX_MESSAGE_BYTES {
        return Err(CoreError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!(
                "IPC message size {} exceeds max {} bytes",
                line.len(),
                MAX_MESSAGE_BYTES
            ),
        )));
    }
    let msg = serde_json::from_str(line.trim())?;
    Ok(msg)
}

/// Lightweight local IPC server running on a background thread.
pub struct IpcServer {
    rx: mpsc::Receiver<IpcMessage>,
    shutdown: Arc<AtomicBool>,
    pipe_name: String,
    handle: Option<JoinHandle<()>>,
}

impl IpcServer {
    /// Start listening on `pipe_name` in a background thread.
    pub fn start(pipe_name: impl Into<String>) -> CoreResult<Self> {
        let pipe_name = pipe_name.into();
        let (tx, rx) = mpsc::channel();
        let (ready_tx, ready_rx) = mpsc::sync_channel::<CoreResult<()>>(1);
        let shutdown = Arc::new(AtomicBool::new(false));
        let shutdown_clone = Arc::clone(&shutdown);
        let pipe_clone = pipe_name.clone();

        let handle = thread::Builder::new()
            .name("dexlet-ipc-server".to_owned())
            .spawn(move || {
                run_server_loop(&pipe_clone, tx, shutdown_clone, ready_tx);
            })?;

        match ready_rx.recv_timeout(Duration::from_secs(2)) {
            Ok(Ok(())) => Ok(Self {
                rx,
                shutdown,
                pipe_name,
                handle: Some(handle),
            }),
            Ok(Err(err)) => {
                shutdown.store(true, Ordering::SeqCst);
                let _ = handle.join();
                Err(err)
            }
            Err(_) => {
                shutdown.store(true, Ordering::SeqCst);
                let _ = handle.join();
                Err(CoreError::Io(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "IPC server failed to initialize in time",
                )))
            }
        }
    }

    /// Start listening on [`DEFAULT_PIPE_NAME`].
    pub fn start_default() -> CoreResult<Self> {
        Self::start(DEFAULT_PIPE_NAME)
    }

    /// Non-blocking poll for the next received [`IpcMessage`].
    pub fn try_recv(&self) -> Option<IpcMessage> {
        self.rx.try_recv().ok()
    }

    /// Wait up to `timeout` for the next [`IpcMessage`].
    pub fn recv_timeout(&self, timeout: Duration) -> Option<IpcMessage> {
        self.rx.recv_timeout(timeout).ok()
    }
}

impl Drop for IpcServer {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
        // Unblock the accept/connect syscall cleanly so the thread exits promptly.
        let _ = send_ipc_message(&self.pipe_name, &IpcMessage::Ping);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Send a single [`IpcMessage`] to the local IPC server at `pipe_name`.
pub fn send_ipc_message(pipe_name: &str, msg: &IpcMessage) -> CoreResult<()> {
    let payload = encode_message(msg)?;
    send_raw_bytes(pipe_name, &payload)
}

#[cfg(windows)]
mod transport {
    use std::io;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{mpsc, Arc};

    use windows_sys::Win32::Foundation::{
        CloseHandle, GetLastError, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED, GENERIC_WRITE,
        INVALID_HANDLE_VALUE,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FlushFileBuffers, ReadFile, WriteFile, OPEN_EXISTING, PIPE_ACCESS_INBOUND,
    };
    use windows_sys::Win32::System::Pipes::{
        ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, WaitNamedPipeW,
        PIPE_READMODE_BYTE, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
    };

    use super::{decode_message, IpcMessage, MAX_MESSAGE_BYTES};
    use crate::error::{CoreError, CoreResult};

    fn to_wide_null(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn run_server_loop(
        pipe_name: &str,
        tx: mpsc::Sender<IpcMessage>,
        shutdown: Arc<AtomicBool>,
        ready_tx: mpsc::SyncSender<CoreResult<()>>,
    ) {
        let wide_name = to_wide_null(pipe_name);
        let buf_size = u32::try_from(MAX_MESSAGE_BYTES).unwrap_or(16_384);

        // Create and reuse a single pipe instance so there is never a gap
        // between disconnecting one client and accepting the next.
        // SAFETY: `wide_name` is null-terminated UTF-16 and security attrs is null.
        let pipe = unsafe {
            CreateNamedPipeW(
                wide_name.as_ptr(),
                PIPE_ACCESS_INBOUND,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                PIPE_UNLIMITED_INSTANCES,
                buf_size,
                buf_size,
                0,
                std::ptr::null(),
            )
        };

        if pipe == INVALID_HANDLE_VALUE {
            let _ = ready_tx.send(Err(CoreError::Io(io::Error::last_os_error())));
            return;
        }

        let _ = ready_tx.send(Ok(()));

        while !shutdown.load(Ordering::SeqCst) {
            // SAFETY: `pipe` is a valid named pipe handle.
            let connected = unsafe { ConnectNamedPipe(pipe, std::ptr::null_mut()) };
            // SAFETY: called immediately after `ConnectNamedPipe`.
            let last_err = unsafe { GetLastError() };

            if (connected != 0 || last_err == ERROR_PIPE_CONNECTED)
                && !shutdown.load(Ordering::SeqCst)
            {
                let mut acc = Vec::new();
                let mut chunk = [0u8; 4096];
                loop {
                    let mut read: u32 = 0;
                    // SAFETY: `pipe` is connected and `chunk` buffer is valid.
                    let ok = unsafe {
                        ReadFile(
                            pipe,
                            chunk.as_mut_ptr(),
                            chunk.len() as u32,
                            &mut read,
                            std::ptr::null_mut(),
                        )
                    };
                    if ok == 0 || read == 0 {
                        break;
                    }
                    acc.extend_from_slice(&chunk[..read as usize]);
                    if acc.len() >= MAX_MESSAGE_BYTES {
                        break;
                    }
                }

                if let Ok(text) = std::str::from_utf8(&acc) {
                    for line in text.lines() {
                        if line.trim().is_empty() {
                            continue;
                        }
                        if let Ok(msg) = decode_message(line) {
                            let _ = tx.send(msg);
                        }
                    }
                }
            }

            // SAFETY: `pipe` is a valid handle owned by this thread.
            unsafe {
                DisconnectNamedPipe(pipe);
            }
        }

        // SAFETY: `pipe` is closed exactly once when the server loop exits.
        unsafe {
            CloseHandle(pipe);
        }
    }

    pub fn send_raw_bytes(pipe_name: &str, payload: &[u8]) -> CoreResult<()> {
        let wide_name = to_wide_null(pipe_name);
        let open_pipe = || {
            // SAFETY: `wide_name` is null-terminated UTF-16.
            unsafe {
                CreateFileW(
                    wide_name.as_ptr(),
                    GENERIC_WRITE,
                    0,
                    std::ptr::null(),
                    OPEN_EXISTING,
                    0,
                    std::ptr::null_mut(),
                )
            }
        };

        let mut handle = open_pipe();
        if handle == INVALID_HANDLE_VALUE {
            // SAFETY: called immediately after `CreateFileW`.
            let err = unsafe { GetLastError() };
            if err == ERROR_PIPE_BUSY {
                // SAFETY: `wide_name` is null-terminated UTF-16; timeout capped at 250 ms.
                let _ = unsafe { WaitNamedPipeW(wide_name.as_ptr(), 250) };
                handle = open_pipe();
            }
        }

        if handle == INVALID_HANDLE_VALUE {
            return Err(CoreError::Io(io::Error::last_os_error()));
        }

        let mut written: u32 = 0;
        let to_write = u32::try_from(payload.len()).unwrap_or(u32::MAX);
        // SAFETY: `handle` is valid and `payload` slice is valid for `to_write` bytes.
        let write_ok = unsafe {
            WriteFile(
                handle,
                payload.as_ptr(),
                to_write,
                &mut written,
                std::ptr::null_mut(),
            )
        };
        let write_err = if write_ok == 0 {
            Some(io::Error::last_os_error())
        } else {
            None
        };

        // SAFETY: `handle` is valid and closed exactly once.
        unsafe {
            let _ = FlushFileBuffers(handle);
            CloseHandle(handle);
        }

        if let Some(err) = write_err {
            Err(CoreError::Io(err))
        } else {
            Ok(())
        }
    }
}

#[cfg(not(windows))]
mod transport {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{mpsc, Arc};
    use std::time::Duration;

    use super::{decode_message, IpcMessage};
    use crate::error::{CoreError, CoreResult};

    pub fn run_server_loop(
        pipe_name: &str,
        tx: mpsc::Sender<IpcMessage>,
        shutdown: Arc<AtomicBool>,
        ready_tx: mpsc::SyncSender<CoreResult<()>>,
    ) {
        let _ = std::fs::remove_file(pipe_name);
        let listener = match UnixListener::bind(pipe_name) {
            Ok(l) => {
                let _ = ready_tx.send(Ok(()));
                l
            }
            Err(err) => {
                let _ = ready_tx.send(Err(CoreError::Io(err)));
                return;
            }
        };

        for stream in listener.incoming() {
            if shutdown.load(Ordering::SeqCst) {
                break;
            }
            let Ok(stream) = stream else {
                continue;
            };
            let reader = BufReader::new(stream);
            for line in reader.lines() {
                let Ok(line) = line else {
                    break;
                };
                if line.trim().is_empty() {
                    continue;
                }
                if let Ok(msg) = decode_message(&line) {
                    let _ = tx.send(msg);
                }
            }
        }

        let _ = std::fs::remove_file(pipe_name);
    }

    pub fn send_raw_bytes(pipe_name: &str, payload: &[u8]) -> CoreResult<()> {
        let mut stream = UnixStream::connect(pipe_name)?;
        let _ = stream.set_write_timeout(Some(Duration::from_millis(250)));
        stream.write_all(payload)?;
        stream.flush()?;
        Ok(())
    }
}

use transport::{run_server_loop, send_raw_bytes};

#[cfg(test)]
mod tests {
    use super::*;

    fn unique_test_pipe(label: &str) -> String {
        let nanos = chrono::Local::now().timestamp_nanos_opt().unwrap_or(0);
        #[cfg(windows)]
        {
            format!(
                r"\\.\pipe\dexlet-test-{label}-{}-{nanos}",
                std::process::id()
            )
        }
        #[cfg(not(windows))]
        {
            std::env::temp_dir()
                .join(format!(
                    "dexlet-test-{label}-{}-{nanos}.sock",
                    std::process::id()
                ))
                .to_string_lossy()
                .into_owned()
        }
    }

    #[test]
    fn json_roundtrip_all_variants() {
        let messages = [
            IpcMessage::FocusTab {
                tab: DashboardTab::Todos,
            },
            IpcMessage::TriggerReaction {
                reaction: PetReaction::TaskComplete,
            },
            IpcMessage::PomodoroSync {
                phase: PomodoroPhase::Focus,
                remaining_secs: 1499,
                is_running: true,
                completed_blocks: 1,
            },
            IpcMessage::PomodoroCommand {
                command: PomodoroCommand::Toggle,
            },
            IpcMessage::WakePet,
            IpcMessage::OpenPopover {
                tab: DashboardTab::Todos,
                dx: 12,
                dy: -420,
                work_w: 1920,
                work_h: 1032,
            },
            IpcMessage::ClosePopover,
            IpcMessage::SettingsUpdated,
            IpcMessage::OpenOnboarding {
                dx: 12,
                dy: -420,
                work_w: 1920,
                work_h: 1032,
            },
            IpcMessage::TogglePomodoro,
            IpcMessage::HotkeyStatus {
                preset: ToggleHotkey::CtrlAltD,
                registered: true,
            },
            IpcMessage::RemindersUpdated,
            IpcMessage::TriggerPreview {
                preview: PreviewKind::Water,
            },
            IpcMessage::Ping,
        ];

        for msg in messages {
            let encoded = encode_message(&msg).unwrap();
            assert!(encoded.ends_with(b"\n"));
            let text = std::str::from_utf8(&encoded).unwrap();
            let decoded = decode_message(text).unwrap();
            assert_eq!(decoded, msg);
        }
    }

    #[test]
    fn local_pipe_delivers_messages() {
        let pipe = unique_test_pipe("roundtrip");
        let server = IpcServer::start(&pipe).unwrap();

        let msg1 = IpcMessage::TriggerReaction {
            reaction: PetReaction::TaskComplete,
        };
        let msg2 = IpcMessage::FocusTab {
            tab: DashboardTab::Pomodoro,
        };

        send_ipc_message(&pipe, &msg1).unwrap();
        send_ipc_message(&pipe, &msg2).unwrap();

        let got1 = server.recv_timeout(Duration::from_secs(2)).unwrap();
        let got2 = server.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(got1, msg1);
        assert_eq!(got2, msg2);
        assert!(server.try_recv().is_none());
    }

    #[test]
    fn sending_to_absent_pipe_returns_error() {
        let pipe = unique_test_pipe("absent");
        let result = send_ipc_message(&pipe, &IpcMessage::Ping);
        assert!(result.is_err());
    }
}
