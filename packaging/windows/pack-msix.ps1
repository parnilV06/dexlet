<#
.SYNOPSIS
  Build Dexlet release binaries, generate Store visual assets, and pack an
  unsigned MSIX package ready for Microsoft Store upload or local WACK testing.
#>

param(
  [string]$Version = "1.0.0",
  [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$StageDir = Join-Path $PSScriptRoot "stage"
$DistDir = Join-Path $RepoRoot "dist"
$ManifestPath = Join-Path $PSScriptRoot "AppxManifest.xml"
$AssetsDir = Join-Path $PSScriptRoot "assets"

if (-not $SkipBuild) {
  Write-Host "Building release binaries..."
  cargo build --release --workspace --manifest-path (Join-Path $RepoRoot "src\Cargo.toml")
  if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed." }
}

Write-Host "Generating MSIX visual assets..."
python (Join-Path $PSScriptRoot "generate-msix-assets.py")
if ($LASTEXITCODE -ne 0) { throw "generate-msix-assets.py failed." }

# Stage clean package layout
if (Test-Path $StageDir) { Remove-Item -Recurse -Force $StageDir }
New-Item -ItemType Directory -Force -Path $StageDir | Out-Null
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

Copy-Item (Join-Path $RepoRoot "src\target\release\dexlet-overlay.exe") $StageDir
Copy-Item (Join-Path $RepoRoot "src\target\release\dexlet-ui.exe") $StageDir
Copy-Item $ManifestPath (Join-Path $StageDir "AppxManifest.xml")
Copy-Item -Recurse $AssetsDir (Join-Path $StageDir "assets")
Copy-Item (Join-Path $RepoRoot "LICENSE") $StageDir
Copy-Item (Join-Path $RepoRoot "NOTICE") $StageDir
Copy-Item (Join-Path $RepoRoot "PRIVACY.md") $StageDir

# Warn if placeholder Partner Center identity values are still present
$manifestText = Get-Content -Raw (Join-Path $StageDir "AppxManifest.xml")
if ($manifestText -match "REPLACE_WITH_PARTNER_CENTER_") {
  Write-Warning "AppxManifest.xml still contains REPLACE_WITH_PARTNER_CENTER_* placeholders!"
  Write-Warning "Replace Name and Publisher with your Partner Center values before submitting to Microsoft Store."
}

# Locate makeappx.exe from Windows 10/11 SDK
$makeappx = Get-Command "makeappx.exe" -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source
if (-not $makeappx) {
  $kitRoot = "${env:ProgramFiles(x86)}\Windows Kits\10\bin"
  if (Test-Path $kitRoot) {
    $makeappx = Get-ChildItem -Path $kitRoot -Recurse -Filter "makeappx.exe" -ErrorAction SilentlyContinue |
      Where-Object { $_.FullName -match "\\x64\\" } |
      Sort-Object FullName -Descending |
      Select-Object -First 1 -ExpandProperty FullName
  }
}

if (-not $makeappx) {
  throw "Could not find makeappx.exe. Install the Windows 10/11 SDK (UWP/Desktop tools) and re-run."
}

$OutMsix = Join-Path $DistDir "Dexlet-$Version-x64.msix"
if (Test-Path $OutMsix) { Remove-Item -Force $OutMsix }

Write-Host "Packing MSIX using $makeappx..."
& $makeappx pack /d $StageDir /p $OutMsix /o
if ($LASTEXITCODE -ne 0) { throw "makeappx.exe failed with exit code $LASTEXITCODE." }

Write-Host ""
Write-Host "Created: $OutMsix"
Write-Host "Next steps before Microsoft Store upload:"
Write-Host "  1. Replace Identity Name & Publisher in packaging\windows\AppxManifest.xml with Partner Center values."
Write-Host "  2. Run Windows App Certification Kit (WACK) against the built MSIX."
Write-Host "  3. Upload the MSIX to Microsoft Partner Center (Store signs it automatically on submission)."
