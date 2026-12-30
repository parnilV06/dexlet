# Winget Submission Guide (`winget-pkgs`)

Once `v1.0.0` is published on GitHub Releases (not draft), Dexlet can be submitted to Microsoft's official `winget-pkgs` repository so users can install it with:

```powershell
winget install ParnilVyawahare.Dexlet
```

## Steps After `v1.0.0` Goes Live

1. Grab the exact SHA-256 hash of `Dexlet-Setup-1.0.0-x64.exe` from the release's `SHA256SUMS.txt`.
2. Install [`wingetcreate`](https://github.com/microsoft/winget-create) (`winget install Microsoft.WingetCreate`).
3. Run:
   ```powershell
   wingetcreate new https://github.com/parnilV06/dexlet/releases/download/v1.0.0/Dexlet-Setup-1.0.0-x64.exe
   ```
4. Suggested manifest values:
   - **PackageIdentifier:** `ParnilVyawahare.Dexlet`
   - **PackageName:** `Dexlet`
   - **Publisher:** `Parnil Vyawahare`
   - **License:** `Apache-2.0`
   - **LicenseUrl:** `https://github.com/parnilV06/dexlet/blob/main/LICENSE`
   - **PrivacyUrl:** `https://dexlet.app/privacy/`
   - **ShortDescription:** `Lightweight, local-first, zero-GPU desktop companion for Windows 11.`
   - **InstallerType:** `inno`
   - **Scope:** `user`
5. Submit the PR to `microsoft/winget-pkgs` via `wingetcreate submit`.
