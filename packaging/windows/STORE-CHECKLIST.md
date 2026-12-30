# Microsoft Store Submission Checklist — Dexlet v1.0.0

## 1. Partner Center Identity Setup
1. Reserve the app name **Dexlet** in [Microsoft Partner Center](https://partner.microsoft.com/dashboard).
2. Open **Product management › Product identity** and copy:
   - `Package/Identity/Name` → replace `REPLACE_WITH_PARTNER_CENTER_IDENTITY` in `packaging/windows/AppxManifest.xml`
   - `Package/Identity/Publisher` → replace `CN=REPLACE_WITH_PARTNER_CENTER_PUBLISHER` in `packaging/windows/AppxManifest.xml`
   - `Package/Properties/PublisherDisplayName` → confirm it matches your Partner Center display name (`Parnil Vyawahare`).
3. Ensure `Version` matches `1.0.0.0` (`Major.Minor.Build.Revision`).

## 2. Build & Certify the MSIX Locally
```powershell
.\packaging\windows\pack-msix.ps1 -Version "1.0.0"
```
Then run **Windows App Certification Kit (WACK)** against `dist\Dexlet-1.0.0-x64.msix` (installs cleanly, launches `dexlet-overlay.exe`, no crashes).

> Note: You do **not** need to buy a code-signing certificate for Microsoft Store submission — Partner Center signs the package automatically during certification.

## 3. Capabilities Rationale (`runFullTrust`)
When Partner Center asks why Dexlet requests the `runFullTrust` restricted capability, paste:

> Dexlet is a native Rust Win32 desktop companion (zero GPU, zero WebView, zero network access). `runFullTrust` is required for:
> 1. Creating a frameless, per-pixel transparent, always-on-top desktop overlay window (`dexlet-overlay.exe`) and an attached popover window (`dexlet-ui.exe`).
> 2. Registering a user-configurable global keyboard shortcut (`Ctrl+Alt+D` by default) to hide or summon the companion.
> 3. Reading the foreground executable filename locally (in memory / local SQLite only) for Screen Time stats and fullscreen auto-hide.
> 4. Local named-pipe IPC between the two binaries and synthesized sound cues via Win32 `PlaySoundW`.
>
> Dexlet intentionally omits `internetClient` and makes zero network requests.

## 4. Store Listing Fields
- **Category:** Productivity *(subcategory: Personal organization)*
- **Pricing:** Free (no in-app purchases, no ads)
- **Privacy Policy URL:** `https://dexlet.app/privacy/` *(update once your production domain is live!)*
- **Support URL:** `https://github.com/parnilV06/dexlet/issues`
- **Website:** `https://dexlet.app`
- **Age Rating (IARC):** Answer *No* to all violent, mature, gambling, social, location-sharing, and purchase questions → rated **Everyone / 3+**.
- **Screenshots:** Upload 3–5 crisp `1366×768` or `1920×1080` PNGs showing:
  1. Dexlet on desktop with the glass popover open on **Stats**
  2. **Focus** mode with the studio headphones & floating mini-pill
  3. **Tasks** + **Notes** List↔Editor
  4. **Reminders** composer + live Water/Break toast pill
  5. **Settings** (personalities, sound cues, tricks, hotkey)

## 5. Short Store Description Draft
> Dexlet is a featherlight, local-first, zero-GPU desktop companion for Windows 11 built in pure Rust. Click the tiny companion to open a quiet dark-glass popover with Screen Time stats, a Focus timer (with live mini-pill and studio headphones), Tasks, Notes, 3-mode Reminders with non-intrusive Water/Break toasts, and cozy procedural micro-sounds. Zero Electron, zero WebView, zero telemetry — everything stays locally in SQLite on your PC.
