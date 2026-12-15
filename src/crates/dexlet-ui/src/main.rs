//! On-demand, zero-GPU `dexlet-ui` companion dashboard process (Phase 4 — Chunk 4.2).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod autostart;
mod input;
mod render;
mod theme;
mod views;

use dexlet_core::{DashboardTab, Storage};
use winit::event_loop::EventLoop;

use crate::app::DashboardApp;

/// Parse `--tab <slug>` CLI argument into a [`DashboardTab`].
///
/// Supports both short slugs (`stats`, `focus`, `tasks`, `notes`, `reminders`,
/// `settings`) and legacy `dexlet-overlay` slugs (`screen_time`, `pomodoro`,
/// `todos`, `notepad`). Defaults safely to [`DashboardTab::ScreenTime`].
pub fn parse_tab_arg(args: impl IntoIterator<Item = String>) -> DashboardTab {
    let mut iter = args.into_iter().skip(1);
    while let Some(arg) = iter.next() {
        if arg == "--tab" {
            if let Some(slug) = iter.next() {
                return match slug.trim().to_ascii_lowercase().as_str() {
                    "stats" | "screen_time" => DashboardTab::ScreenTime,
                    "focus" | "pomodoro" => DashboardTab::Pomodoro,
                    "tasks" | "todos" => DashboardTab::Todos,
                    "notes" | "notepad" => DashboardTab::Notepad,
                    "reminders" => DashboardTab::Reminders,
                    "settings" => DashboardTab::Settings,
                    _ => DashboardTab::ScreenTime,
                };
            }
        }
    }
    DashboardTab::ScreenTime
}

fn main() {
    let initial_tab = parse_tab_arg(std::env::args());

    let storage = match Storage::open_default() {
        Ok(storage) => storage,
        Err(err) => {
            eprintln!("dexlet-ui: failed to open SQLite storage: {err}");
            std::process::exit(1);
        }
    };

    let event_loop = match EventLoop::new() {
        Ok(el) => el,
        Err(err) => {
            eprintln!("dexlet-ui: failed to initialize event loop: {err}");
            std::process::exit(1);
        }
    };

    let mut app = DashboardApp::new(storage, initial_tab);
    if let Err(err) = event_loop.run_app(&mut app) {
        eprintln!("dexlet-ui: event loop exited with error: {err}");
        std::process::exit(1);
    }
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
        // Missing or unknown values fall back safely to ScreenTime.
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
}
