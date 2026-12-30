/**
 * Centralized site metadata, download links, and release facts.
 * Swap the TODO placeholders here in one edit when publishing.
 */

export const SITE_CONFIG = {
  name: "Dexlet",
  tagline: "Your quiet Windows companion.",
  description:
    "A featherlight, local-first, zero-GPU desktop companion for Windows 11 built in pure Rust. Focus timer, tasks, notes, reminders, and screen time attached right to your pet.",

  // TODO: Replace with your production domain (no trailing slash).
  siteUrl: "https://dexlet.app",

  // Real GitHub repository URL from `git remote get-url origin`.
  githubRepoUrl: "https://github.com/parnilV06/dexlet",
  githubIssuesUrl: "https://github.com/parnilV06/dexlet/issues",

  // Author credit link in footer.
  authorName: "Parnil Vyawahare",
  authorUrl: "https://parnil.me",

  // TODO: Paste your live Microsoft Store listing URL when published.
  // Leaving this empty shows a clean "Coming soon — placeholder link" state.
  microsoftStoreUrl: "",

  // TODO: Paste your direct Windows 11 x64 installer / portable ZIP release URL.
  // Leaving this empty shows a clean placeholder notice instead of dead-ending.
  directExeUrl: "",

  // Release & technical metadata (verified against repo src/ and README.md)
  appVersion: "v0.1.0",
  displayVersion: "v1.0.0",
  overlayBinaryName: "dexlet-overlay.exe",
  overlaySizeMb: "2.26 MB",
  uiBinaryName: "dexlet-ui.exe",
  uiSizeMb: "4.46 MB",
  combinedSizeMb: "~6.72 MB",
  testCount: 110,
  msrv: "1.89+",
  targetOs: "Windows 11 x64",
  license: "MIT OR Apache-2.0",
  cargoLicense: "MIT OR Apache-2.0",
  dbPathWindows: "%LOCALAPPDATA%\\Dexlet\\dexlet.db",

  // Commands
  buildCommand: "cargo build --release --workspace --manifest-path src/Cargo.toml",
  runOverlayCommand: 'Start-Process ".\\src\\target\\release\\dexlet-overlay.exe"',
  runUiCommand: "cargo run -p dexlet-ui --manifest-path src/Cargo.toml -- --tab stats",
  testCommand: "cargo test --workspace --manifest-path src/Cargo.toml",
  clippyCommand: "cargo clippy --workspace --all-targets --manifest-path src/Cargo.toml -- -D warnings",
  fmtCommand: "cargo fmt --all --manifest-path src/Cargo.toml -- --check",
  treeCommand: "cargo tree -p dexlet-ui --manifest-path src/Cargo.toml",

  // OG image served statically from public/
  ogImagePath: "/og-dexlet.png",
} as const;

export function absoluteUrl(path: string): string {
  const base = SITE_CONFIG.siteUrl.replace(/\/+$/, "");
  const clean = path.startsWith("/") ? path : `/${path}`;
  return `${base}${clean}`;
}
