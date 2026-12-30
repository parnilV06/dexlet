//! Pure-Rust procedural micro-sound synthesizer and safe Win32 async playback.
//!
//! Generates short `24 kHz` 16-bit mono PCM WAV buffers completely in memory
//! (zero bundled audio files, zero heavy audio crates). Playback uses Win32
//! `PlaySoundW(..., SND_MEMORY | SND_ASYNC | SND_NODEFAULT)` while retaining the
//! active buffer in [`SoundEngine`] until replaced or dropped so async reads
//! never touch freed memory.

use std::f32::consts::TAU;
use std::time::{Duration, Instant};

use dexlet_core::{PetPersonality, SoundCue};

/// Output sample rate in Hz (compact, crisp for crystalline UI chimes).
pub const SAMPLE_RATE: u32 = 24_000;

/// Minimum spacing between passive/non-priority cues to prevent audio spam.
pub const COOLDOWN: Duration = Duration::from_millis(120);

/// Mute context evaluated before playing any sound cue.
#[derive(Debug, Clone, Copy)]
pub struct SoundGuards {
    pub enabled: bool,
    pub volume: u8,
    pub asleep: bool,
    pub manual_hidden: bool,
    pub fullscreen_suppressed: bool,
    pub focus_active: bool,
    pub personality: PetPersonality,
}

impl SoundGuards {
    /// Returns `true` when `cue` is allowed to play right now.
    pub fn allows(&self, cue: SoundCue) -> bool {
        if !self.enabled || self.volume == 0 {
            return false;
        }
        if cue.is_passive() {
            return !self.asleep
                && !self.manual_hidden
                && !self.fullscreen_suppressed
                && !self.focus_active
                && self.personality.allows_passive_sfx();
        }
        true
    }
}

/// Stateful sound engine keeping the active WAV buffer alive for async playback.
pub struct SoundEngine {
    #[cfg_attr(not(windows), allow(dead_code))]
    active_wav: Option<Vec<u8>>,
    last_played_at: Option<Instant>,
}

impl Default for SoundEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl SoundEngine {
    /// Create a new idle [`SoundEngine`].
    pub fn new() -> Self {
        Self {
            active_wav: None,
            last_played_at: None,
        }
    }

    /// Synthesize and play `cue` if `guards` and cooldown allow.
    /// Returns `true` when a cue was dispatched.
    pub fn play(&mut self, cue: SoundCue, guards: &SoundGuards, now: Instant) -> bool {
        if !guards.allows(cue) {
            return false;
        }
        if !cue.bypasses_cooldown() {
            if let Some(prev) = self.last_played_at {
                if now.saturating_duration_since(prev) < COOLDOWN {
                    return false;
                }
            }
        }

        let wav = synthesize_wav(cue, guards.volume);
        if wav.len() <= 44 {
            return false;
        }

        // Stop any prior async read before replacing the heap buffer so
        // PlaySoundW never reads freed memory.
        stop_active_sound();
        self.active_wav = Some(wav);
        self.last_played_at = Some(now);
        if let Some(buf) = self.active_wav.as_deref() {
            play_wav_memory(buf);
        }
        true
    }

    /// Play `cue` directly as an explicit user-triggered preview (still honors
    /// master `enabled` and `volume == 0`).
    pub fn play_preview(&mut self, cue: SoundCue, enabled: bool, volume: u8, now: Instant) -> bool {
        if !enabled || volume == 0 {
            return false;
        }
        let wav = synthesize_wav(cue, volume);
        stop_active_sound();
        self.active_wav = Some(wav);
        self.last_played_at = Some(now);
        if let Some(buf) = self.active_wav.as_deref() {
            play_wav_memory(buf);
        }
        true
    }
}

impl Drop for SoundEngine {
    fn drop(&mut self) {
        stop_active_sound();
    }
}

/// Expected duration in milliseconds for each [`SoundCue`].
pub const fn cue_duration_ms(cue: SoundCue) -> u32 {
    match cue {
        SoundCue::TaskComplete => 280,
        SoundCue::NoteAdded => 120,
        SoundCue::ReminderGeneral => 340,
        SoundCue::ReminderWater => 260,
        SoundCue::ReminderBreak => 450,
        SoundCue::Glide => 380,
        SoundCue::FocusComplete => 450,
        SoundCue::PetPlayful => 65,
    }
}

/// Synthesize a 16-bit mono PCM WAV buffer at [`SAMPLE_RATE`] Hz for `cue`.
pub fn synthesize_wav(cue: SoundCue, volume: u8) -> Vec<u8> {
    let duration_ms = cue_duration_ms(cue);
    let sample_count = ((u64::from(SAMPLE_RATE) * u64::from(duration_ms)) / 1000) as usize;
    let gain = (f32::from(volume.min(100)) / 100.0) * 0.55;

    let mut samples = Vec::with_capacity(sample_count);
    for i in 0..sample_count {
        let t = i as f32 / SAMPLE_RATE as f32;
        let raw = if gain <= 0.0 {
            0.0
        } else {
            sample_cue(cue, t) * gain
        };
        let clamped = if raw.is_finite() {
            raw.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        samples.push((clamped * f32::from(i16::MAX)).round() as i16);
    }

    encode_pcm16_wav(&samples, SAMPLE_RATE)
}

fn sample_cue(cue: SoundCue, t: f32) -> f32 {
    match cue {
        // Warm rising marimba/bell triad: C6 -> E6 -> G6 (~280 ms)
        SoundCue::TaskComplete => {
            note_marimba(t, 0.00, 1046.5, 0.22, 0.42)
                + note_marimba(t, 0.065, 1318.5, 0.21, 0.40)
                + note_marimba(t, 0.13, 1568.0, 0.20, 0.45)
        }
        // Cozy soft pluck + hollow fifth blip: F5 -> C6 (~120 ms)
        SoundCue::NoteAdded => {
            note_pluck(t, 0.00, 698.46, 0.085, 0.44) + note_pluck(t, 0.042, 1046.5, 0.085, 0.36)
        }
        // Bright friendly two-note Aurora chime: A5 -> E6 (~340 ms)
        SoundCue::ReminderGeneral => {
            note_chime(t, 0.00, 880.0, 0.22, 0.46) + note_chime(t, 0.11, 1318.5, 0.25, 0.48)
        }
        // Playful liquid droplet "bloop": 420 Hz -> 980 Hz + bubble pop harmonic (~260 ms)
        SoundCue::ReminderWater => {
            let bloop = pitch_bend_tone(t, 0.00, 420.0, 980.0, 0.14, 0.56);
            let bubble = pitch_bend_tone(t, 0.11, 680.0, 1280.0, 0.10, 0.30);
            bloop + bubble
        }
        // Calm singing-bowl fifth: E5 + B5 gentle swell & decay (~450 ms)
        SoundCue::ReminderBreak => {
            let env = swell_env(t, 0.45, 0.045, 3.6);
            let e5 = (TAU * 659.25 * t).sin() * 0.52 + (TAU * 1318.5 * t).sin() * 0.10;
            let b5 = (TAU * 987.77 * t).sin() * 0.34 + (TAU * 1975.5 * t).sin() * 0.06;
            (e5 + b5) * env * 0.52
        }
        // Airy harmonic shimmer whoosh (~380 ms)
        SoundCue::Glide => {
            let env = swell_env(t, 0.38, 0.075, 4.5);
            let sweep = 260.0 + 360.0 * (t / 0.38).clamp(0.0, 1.0);
            let shimmer = (TAU * sweep * t).sin() * 0.40 + (TAU * (sweep * 2.0) * t).sin() * 0.16;
            // Deterministic soft pseudo-noise breath (LCG, zero allocations)
            let hash = ((t * SAMPLE_RATE as f32) as u32)
                .wrapping_mul(1_664_525)
                .wrapping_add(1_013_904_223);
            let breath = ((hash >> 16) as f32 / 32_768.0 - 1.0) * 0.08;
            (shimmer + breath) * env * 0.52
        }
        // Celebratory 4-note pentatonic arpeggio: C5 -> G5 -> B5 -> E6 (~450 ms)
        SoundCue::FocusComplete => {
            note_chime(t, 0.00, 523.25, 0.24, 0.36)
                + note_chime(t, 0.08, 783.99, 0.24, 0.38)
                + note_chime(t, 0.16, 987.77, 0.24, 0.40)
                + note_chime(t, 0.24, 1318.5, 0.28, 0.48)
        }
        // Ultra-subtle quick synth chirp: G5 -> C6 (~65 ms)
        SoundCue::PetPlayful => pitch_bend_tone(t, 0.00, 783.99, 1046.5, 0.062, 0.38),
    }
}

fn note_marimba(t: f32, start: f32, freq: f32, dur: f32, amp: f32) -> f32 {
    let dt = t - start;
    if dt < 0.0 || dt > dur {
        return 0.0;
    }
    let env = ad_env(dt, dur, 0.004, 14.0);
    let body = (TAU * freq * dt).sin() * 0.78;
    let overtone = (TAU * freq * 2.0 * dt).sin() * 0.18 * (-dt * 26.0).exp();
    let click_free_tri = soft_triangle(TAU * freq * dt) * 0.10;
    (body + overtone + click_free_tri) * env * amp
}

fn note_pluck(t: f32, start: f32, freq: f32, dur: f32, amp: f32) -> f32 {
    let dt = t - start;
    if dt < 0.0 || dt > dur {
        return 0.0;
    }
    let env = ad_env(dt, dur, 0.003, 24.0);
    let fund = (TAU * freq * dt).sin() * 0.76;
    let fifth = (TAU * freq * 1.5 * dt).sin() * 0.22 * (-dt * 30.0).exp();
    (fund + fifth) * env * amp
}

fn note_chime(t: f32, start: f32, freq: f32, dur: f32, amp: f32) -> f32 {
    let dt = t - start;
    if dt < 0.0 || dt > dur {
        return 0.0;
    }
    let env = ad_env(dt, dur, 0.006, 9.5);
    let fund = (TAU * freq * dt).sin() * 0.72;
    let harm2 = (TAU * freq * 2.0 * dt).sin() * 0.22 * (-dt * 16.0).exp();
    let harm3 = (TAU * freq * 3.0 * dt).sin() * 0.08 * (-dt * 28.0).exp();
    (fund + harm2 + harm3) * env * amp
}

fn pitch_bend_tone(t: f32, start: f32, f0: f32, f1: f32, dur: f32, amp: f32) -> f32 {
    let dt = t - start;
    if dt < 0.0 || dt > dur {
        return 0.0;
    }
    let u = (dt / dur).clamp(0.0, 1.0);
    // Integrated instantaneous linear sweep phase: f0*dt + 0.5*(f1-f0)*dt^2/dur
    let phase = TAU * (f0 * dt + 0.5 * (f1 - f0) * dt * u);
    let env = ad_env(dt, dur, 0.005, 11.0);
    (phase.sin() * 0.85 + (phase * 2.0).sin() * 0.15) * env * amp
}

fn soft_triangle(phase: f32) -> f32 {
    (2.0 / std::f32::consts::PI) * phase.sin().asin()
}

fn ad_env(dt: f32, dur: f32, attack: f32, decay: f32) -> f32 {
    let atk = (dt / attack).clamp(0.0, 1.0);
    let tail = ((dur - dt) / 0.012).clamp(0.0, 1.0);
    atk * (-dt * decay).exp() * tail
}

fn swell_env(t: f32, dur: f32, attack: f32, decay: f32) -> f32 {
    if t < 0.0 || t > dur {
        return 0.0;
    }
    let atk = (t / attack).clamp(0.0, 1.0);
    let smooth_atk = atk * atk * (3.0 - 2.0 * atk);
    let tail = ((dur - t) / 0.030).clamp(0.0, 1.0);
    smooth_atk * (-t * decay).exp() * tail
}

fn encode_pcm16_wav(samples: &[i16], sample_rate: u32) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let riff_size = 36u32.saturating_add(data_bytes);
    let byte_rate = sample_rate.saturating_mul(2);

    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

#[cfg(windows)]
fn play_wav_memory(wav: &[u8]) {
    use windows_sys::Win32::Media::Audio::{
        PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT, SND_NOWAIT,
    };
    unsafe {
        let _ = PlaySoundW(
            wav.as_ptr().cast::<u16>(),
            std::ptr::null_mut(),
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT | SND_NOWAIT,
        );
    }
}

#[cfg(windows)]
fn stop_active_sound() {
    use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC};
    unsafe {
        let _ = PlaySoundW(std::ptr::null(), std::ptr::null_mut(), SND_ASYNC);
    }
}

#[cfg(not(windows))]
fn play_wav_memory(_wav: &[u8]) {}

#[cfg(not(windows))]
fn stop_active_sound() {}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_CUES: [SoundCue; 8] = [
        SoundCue::TaskComplete,
        SoundCue::NoteAdded,
        SoundCue::ReminderGeneral,
        SoundCue::ReminderWater,
        SoundCue::ReminderBreak,
        SoundCue::Glide,
        SoundCue::FocusComplete,
        SoundCue::PetPlayful,
    ];

    fn default_guards() -> SoundGuards {
        SoundGuards {
            enabled: true,
            volume: 45,
            asleep: false,
            manual_hidden: false,
            fullscreen_suppressed: false,
            focus_active: false,
            personality: PetPersonality::Balanced,
        }
    }

    #[test]
    fn every_cue_produces_valid_bounded_pcm16_wav() {
        for cue in ALL_CUES {
            let wav = synthesize_wav(cue, 60);
            assert!(wav.len() > 44);
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
            assert_eq!(&wav[12..16], b"fmt ");
            assert_eq!(&wav[36..40], b"data");

            let expected_samples =
                ((u64::from(SAMPLE_RATE) * u64::from(cue_duration_ms(cue))) / 1000) as usize;
            let data_len = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]) as usize;
            assert_eq!(data_len, expected_samples * 2, "sample count for {cue:?}");
            assert_eq!(wav.len(), 44 + data_len);

            let mut max_abs = 0i32;
            for chunk in wav[44..].as_chunks::<2>().0 {
                let sample = i16::from_le_bytes([chunk[0], chunk[1]]);
                max_abs = max_abs.max(i32::from(sample).abs());
            }
            assert!(max_abs > 500, "cue {cue:?} unexpectedly silent: {max_abs}");
            assert!(max_abs <= i32::from(i16::MAX));
        }
    }

    #[test]
    fn zero_volume_produces_silence_and_guards_block_passive_cues() {
        let silent = synthesize_wav(SoundCue::TaskComplete, 0);
        for chunk in silent[44..].as_chunks::<2>().0 {
            assert_eq!(i16::from_le_bytes([chunk[0], chunk[1]]), 0);
        }

        let base = default_guards();
        assert!(!SoundGuards {
            enabled: false,
            ..base
        }
        .allows(SoundCue::TaskComplete));
        assert!(!SoundGuards { volume: 0, ..base }.allows(SoundCue::ReminderWater));

        // Passive cues muted in Serious, Focus, asleep, hidden, fullscreen.
        for g in [
            SoundGuards {
                asleep: true,
                ..base
            },
            SoundGuards {
                manual_hidden: true,
                ..base
            },
            SoundGuards {
                fullscreen_suppressed: true,
                ..base
            },
            SoundGuards {
                focus_active: true,
                ..base
            },
            SoundGuards {
                personality: PetPersonality::Serious,
                ..base
            },
        ] {
            assert!(!g.allows(SoundCue::Glide));
            assert!(!g.allows(SoundCue::PetPlayful));
            assert!(g.allows(SoundCue::TaskComplete));
            assert!(g.allows(SoundCue::ReminderWater));
        }
    }

    #[test]
    fn cooldown_debounces_passive_but_never_blocks_priority_cues() {
        let t0 = Instant::now();
        let guards = default_guards();
        let mut engine = SoundEngine::new();
        assert!(engine.play(SoundCue::PetPlayful, &guards, t0));
        assert!(!engine.play(
            SoundCue::PetPlayful,
            &guards,
            t0 + Duration::from_millis(50)
        ));
        assert!(engine.play(
            SoundCue::TaskComplete,
            &guards,
            t0 + Duration::from_millis(50)
        ));
        assert!(engine.play(
            SoundCue::PetPlayful,
            &guards,
            t0 + Duration::from_millis(200)
        ));
    }
}
