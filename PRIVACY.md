# Privacy Policy for Dexlet

**Last updated:** December 30, 2026

Dexlet is designed to be **100% local-first**. Your activity, focus sessions, tasks, notes, reminders, and preferences stay exclusively on your Windows device.

## 1. Information Dexlet Collects — None Off-Device

Dexlet **does not** collect, transmit, sell, rent, or share any personal information or usage data with the developer or any third party.

- **Zero network requests:** Dexlet contains no HTTP client, analytics SDK, crash-reporting SDK, advertising SDK, or cloud sync service.
- **Zero accounts:** No sign-up, login, email address, or subscription is required.
- **Zero telemetry:** No diagnostics, metrics, or behavioral events ever leave your computer.

## 2. Information Processed Locally on Your Device

To provide its core desktop productivity features, Dexlet processes and stores the following data **only on your local machine** in an SQLite database at `%LOCALAPPDATA%\Dexlet\dexlet.db` (or the app's isolated package `LocalCache\Local\Dexlet\dexlet.db` folder when installed via the Microsoft Store):

- **Screen Time activity:** While running, Dexlet queries the Windows foreground window API to read the active application's executable filename (for example, `Code.exe`) and human-readable display name, plus system idle time from `GetLastInputInfo`, to calculate local daily totals and coding-focus share. Window titles, document contents, screenshots, keystrokes, and clipboard contents are **never** recorded or stored. Dexlet's own processes (`dexlet-overlay.exe`, `dexlet-ui.exe`) are excluded from tracking.
- **Fullscreen detection:** Dexlet checks foreground window bounds locally only to hide itself automatically during fullscreen games or videos.
- **Productivity data:** Your Focus (Pomodoro) session history, To-Do tasks, Quick Notes, Reminders, pet name, window anchor position, and app settings are stored solely in your local SQLite database.
- **Local IPC:** `dexlet-overlay.exe` and `dexlet-ui.exe` communicate only with each other through local Windows named pipes (`\\.\pipe\dexlet-ipc` and `\\.\pipe\dexlet-ui-ipc`). Nothing is exposed over TCP/UDP or the network.

## 3. Windows Permissions & Capabilities

- **Desktop execution (`runFullTrust` in Microsoft Store builds):** Required so Dexlet can display a transparent always-on-top desktop companion window, register a user-configurable global shortcut (`Ctrl+Alt+D` by default), read the foreground executable name for local Screen Time stats, and play synthesized sound cues via Win32 `PlaySoundW`.
- **No internet capability:** Microsoft Store builds explicitly omit the `internetClient` capability.

## 4. Deleting Your Data & Uninstalling

You remain in full control of your data at all times:

1. **Uninstall Dexlet:**
   - **Microsoft Store:** Remove via *Windows Settings › Apps › Installed apps › Dexlet*. Windows automatically deletes the packaged app's local database.
   - **Inno Setup / Portable:** Close Dexlet from the system tray, then run the uninstaller (or delete the portable folder).
2. **Delete local data manually:** For unpackaged installs, delete the folder `%LOCALAPPDATA%\Dexlet\` (which contains `dexlet.db`, `dexlet.db-wal`, and `dexlet.db-shm`).

## 5. Children's Privacy

Because Dexlet collects and transmits no personal data of any kind, it does not knowingly collect personal information from children or any other users.

## 6. Changes to This Policy

If a future version of Dexlet ever changes how data is handled, this policy will be updated in the repository and on the website before that version ships, along with a revised "Last updated" date.

## 7. Contact

If you have questions about this privacy policy or Dexlet's local data handling, please open an issue on GitHub:

- **GitHub Issues:** https://github.com/parnilV06/dexlet/issues
