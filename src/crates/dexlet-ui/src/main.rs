//! Pet-attached, zero-GPU glass popover (`dexlet-ui`) built on `cpui`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod autostart;
mod spring;
mod theme;
mod views;

use cpui::{Appearance, Options};
use dexlet_core::{DashboardTab, Storage};

use crate::app::{DashboardApp, PopoverAnchor, StartupConfig};
use crate::theme::aurora_theme;

/// Logical popover window size, including the 12 px shadow margin.
pub const POPOVER_WINDOW_W: f32 = 392.0;
pub const POPOVER_WINDOW_H: f32 = 552.0;

/// Parse `--tab <slug>` CLI argument into a [`DashboardTab`].
///
/// Supports short slugs (`stats`, `focus`, `tasks`, `notes`, `reminders`,
/// `settings`) and legacy aliases (`screen_time`, `pomodoro`, `todos`,
/// `notepad`). Defaults safely to [`DashboardTab::ScreenTime`] (`Stats`)
/// because clicking Dexlet opens Stats by default.
pub fn parse_tab_arg(args: impl IntoIterator<Item = String>) -> DashboardTab {
    let mut iter = args.into_iter().skip(1);
    while let Some(arg) = iter.next() {
        if arg == "--tab" {
            if let Some(slug) = iter.next() {
                return DashboardTab::from_slug(&slug).unwrap_or(DashboardTab::ScreenTime);
            }
        }
    }
    DashboardTab::ScreenTime
}

/// Parse the full command line into a startup configuration.
pub fn parse_startup_config(
    args: impl IntoIterator<Item = String>,
) -> (DashboardTab, StartupConfig) {
    let args: Vec<String> = args.into_iter().collect();
    let tab = parse_tab_arg(args.clone());
    let mut onboarding = false;
    let mut toggle_pomodoro = false;
    let mut dx = None;
    let mut dy = None;
    let mut work_w = None;
    let mut work_h = None;

    let mut iter = args.into_iter().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--onboarding" => onboarding = true,
            "--start-focus" => toggle_pomodoro = true,
            "--dx" => dx = iter.next().and_then(|v| v.trim().parse::<i32>().ok()),
            "--dy" => dy = iter.next().and_then(|v| v.trim().parse::<i32>().ok()),
            "--work-w" => work_w = iter.next().and_then(|v| v.trim().parse::<i32>().ok()),
            "--work-h" => work_h = iter.next().and_then(|v| v.trim().parse::<i32>().ok()),
            _ => {}
        }
    }

    let anchor = match (dx, dy, work_w, work_h) {
        (Some(dx), Some(dy), Some(work_w), Some(work_h)) if work_w > 0 && work_h > 0 => {
            Some(PopoverAnchor {
                dx,
                dy,
                work_w,
                work_h,
            })
        }
        _ => None,
    };

    (
        tab,
        StartupConfig {
            tab,
            onboarding,
            anchor,
            toggle_pomodoro,
        },
    )
}

fn main() -> std::process::ExitCode {
    let (_, config) = parse_startup_config(std::env::args());
    let initial_tab = config.tab;

    let storage = match Storage::open_default() {
        Ok(storage) => storage,
        Err(err) => {
            eprintln!("dexlet-ui: failed to open SQLite storage: {err}");
            return std::process::ExitCode::FAILURE;
        }
    };

    let theme = aurora_theme();
    let options = Options::new("Dexlet")
        .size(POPOVER_WINDOW_W, POPOVER_WINDOW_H)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .appearance(Appearance::Dark)
        .themes(theme, theme);

    let app = DashboardApp::new(storage, initial_tab, config);
    if let Err(err) = cpui::run(options, app) {
        eprintln!("dexlet-ui: cpui exited with error: {err}");
        return std::process::ExitCode::FAILURE;
    }

    std::process::ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn parse_tab_arg_maps_all_valid_slugs_and_defaults_safely() {
        assert_eq!(
            parse_tab_arg(args(&["dexlet-ui", "--tab", "stats"])),
            DashboardTab::ScreenTime
        );
        assert_eq!(
            parse_tab_arg(args(&["dexlet-ui", "--tab", "screen_time"])),
            DashboardTab::ScreenTime
        );
        assert_eq!(
            parse_tab_arg(args(&["dexlet-ui", "--tab", "focus"])),
            DashboardTab::Pomodoro
        );
        assert_eq!(
            parse_tab_arg(args(&["dexlet-ui", "--tab", "pomodoro"])),
            DashboardTab::Pomodoro
        );
        assert_eq!(
            parse_tab_arg(args(&["dexlet-ui", "--tab", "tasks"])),
            DashboardTab::Todos
        );
        assert_eq!(
            parse_tab_arg(args(&["dexlet-ui", "--tab", "todos"])),
            DashboardTab::Todos
        );
        assert_eq!(
            parse_tab_arg(args(&["dexlet-ui", "--tab", "notes"])),
            DashboardTab::Notepad
        );
        assert_eq!(
            parse_tab_arg(args(&["dexlet-ui", "--tab", "notepad"])),
            DashboardTab::Notepad
        );
        assert_eq!(
            parse_tab_arg(args(&["dexlet-ui", "--tab", "reminders"])),
            DashboardTab::Reminders
        );
        assert_eq!(
            parse_tab_arg(args(&["dexlet-ui", "--tab", "settings"])),
            DashboardTab::Settings
        );
        // Missing or unknown values fall back to Stats (the primary default screen).
        assert_eq!(
            parse_tab_arg(args(&["dexlet-ui"])),
            DashboardTab::ScreenTime
        );
        assert_eq!(
            parse_tab_arg(args(&["dexlet-ui", "--tab"])),
            DashboardTab::ScreenTime
        );
        assert_eq!(
            parse_tab_arg(args(&["dexlet-ui", "--tab", "unknown"])),
            DashboardTab::ScreenTime
        );
    }

    #[test]
    fn parse_startup_config_reads_anchor_and_flags() {
        let (_, cfg) = parse_startup_config(args(&[
            "dexlet-ui",
            "--tab",
            "tasks",
            "--dx",
            "20",
            "--dy",
            "-430",
            "--work-w",
            "1920",
            "--work-h",
            "1032",
            "--onboarding",
            "--start-focus",
        ]));
        assert_eq!(cfg.tab, DashboardTab::Todos);
        assert!(cfg.onboarding);
        assert!(cfg.toggle_pomodoro);
        assert_eq!(
            cfg.anchor,
            Some(PopoverAnchor {
                dx: 20,
                dy: -430,
                work_w: 1920,
                work_h: 1032,
            })
        );

        // Missing or invalid anchor values yield no anchor instead of panicking.
        let (_, cfg) = parse_startup_config(args(&["dexlet-ui", "--dx", "10", "--dy", "nope"]));
        assert!(cfg.anchor.is_none());
        assert!(!cfg.onboarding);
    }
}
