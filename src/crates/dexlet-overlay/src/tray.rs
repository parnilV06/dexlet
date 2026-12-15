//! Native system tray icon (procedural `32×32` RGBA), menu events, and
//! `dexlet-ui` dashboard IPC/spawn launcher.

use std::process::Command;

use dexlet_core::ipc::{send_ipc_message, UI_PIPE_NAME};
use dexlet_core::palette::{AURORA_MINT, MIDNIGHT_ABYSS};
use dexlet_core::{DashboardTab, IpcMessage};
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Rect, Transform};
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use crate::radial_wheel::tab_slug;

/// Actions emitted from the native system tray menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    OpenDashboard,
    TogglePomodoro,
    ToggleSleep,
    ResetPosition,
    Quit,
}

/// Manages the persistent system tray icon and its context menu.
pub struct OverlayTray {
    _tray: TrayIcon,
    open_dashboard_id: MenuId,
    toggle_pomodoro_id: MenuId,
    toggle_sleep_id: MenuId,
    reset_position_id: MenuId,
    quit_id: MenuId,
}

impl OverlayTray {
    /// Build and register the system tray icon and menu.
    pub fn new() -> Option<Self> {
        let menu = Menu::new();
        let open_dashboard = MenuItem::new("Open Dashboard", true, None);
        let toggle_pomodoro = MenuItem::new("Start / Pause Pomodoro", true, None);
        let toggle_sleep = MenuItem::new("Toggle Sleep", true, None);
        let reset_position = MenuItem::new("Reset Position", true, None);
        let sep = PredefinedMenuItem::separator();
        let quit = MenuItem::new("Quit Dexlet", true, None);

        let open_dashboard_id = open_dashboard.id().clone();
        let toggle_pomodoro_id = toggle_pomodoro.id().clone();
        let toggle_sleep_id = toggle_sleep.id().clone();
        let reset_position_id = reset_position.id().clone();
        let quit_id = quit.id().clone();

        let _ = menu.append(&open_dashboard);
        let _ = menu.append(&toggle_pomodoro);
        let _ = menu.append(&toggle_sleep);
        let _ = menu.append(&reset_position);
        let _ = menu.append(&sep);
        let _ = menu.append(&quit);

        let rgba = build_tray_rgba_32()?;
        let icon = Icon::from_rgba(rgba, 32, 32).ok()?;

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Dexlet")
            .with_icon(icon)
            .build()
            .ok()?;

        Some(Self {
            _tray: tray,
            open_dashboard_id,
            toggle_pomodoro_id,
            toggle_sleep_id,
            reset_position_id,
            quit_id,
        })
    }

    /// Non-blocking poll for the next menu item activation.
    pub fn poll_action(&self) -> Option<TrayAction> {
        let event = MenuEvent::receiver().try_recv().ok()?;
        let id = event.id;
        if id == self.open_dashboard_id {
            Some(TrayAction::OpenDashboard)
        } else if id == self.toggle_pomodoro_id {
            Some(TrayAction::TogglePomodoro)
        } else if id == self.toggle_sleep_id {
            Some(TrayAction::ToggleSleep)
        } else if id == self.reset_position_id {
            Some(TrayAction::ResetPosition)
        } else if id == self.quit_id {
            Some(TrayAction::Quit)
        } else {
            None
        }
    }
}

/// Focus an existing `dexlet-ui` instance via IPC or spawn the sibling binary.
pub fn open_or_focus_dashboard(tab: DashboardTab) {
    let msg = IpcMessage::FocusTab { tab };
    if send_ipc_message(UI_PIPE_NAME, &msg).is_ok() {
        return;
    }

    let Ok(current_exe) = std::env::current_exe() else {
        return;
    };
    let Some(dir) = current_exe.parent() else {
        return;
    };
    let exe_name = if cfg!(windows) {
        "dexlet-ui.exe"
    } else {
        "dexlet-ui"
    };
    let ui_path = dir.join(exe_name);
    let _ = Command::new(ui_path)
        .arg("--tab")
        .arg(tab_slug(tab))
        .spawn();
}

/// Rasterize a crisp `32 × 32` unpremultiplied RGBA Dexlet hexagon tray icon.
pub fn build_tray_rgba_32() -> Option<Vec<u8>> {
    let mut pixmap = Pixmap::new(32, 32)?;
    pixmap.fill(Color::TRANSPARENT);

    let mut mint = Paint {
        anti_alias: true,
        ..Default::default()
    };
    mint.set_color_rgba8(
        AURORA_MINT[0],
        AURORA_MINT[1],
        AURORA_MINT[2],
        AURORA_MINT[3],
    );

    let mut abyss = Paint {
        anti_alias: true,
        ..Default::default()
    };
    abyss.set_color_rgba8(
        MIDNIGHT_ABYSS[0],
        MIDNIGHT_ABYSS[1],
        MIDNIGHT_ABYSS[2],
        MIDNIGHT_ABYSS[3],
    );

    if let Some(outer) = hex_path(16.0, 16.0, 13.5, 12.0) {
        pixmap.fill_path(
            &outer,
            &mint,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
    if let Some(visor) = hex_path(16.0, 16.0, 9.2, 6.8) {
        pixmap.fill_path(
            &visor,
            &abyss,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
    for ex in [11.5_f32, 18.0_f32] {
        if let Some(rect) = Rect::from_xywh(ex, 13.5, 2.5, 5.0) {
            let eye = PathBuilder::from_rect(rect);
            pixmap.fill_path(&eye, &mint, FillRule::Winding, Transform::identity(), None);
        }
    }

    // Unpremultiply `tiny-skia` pixels for `tray_icon::Icon::from_rgba`.
    let mut rgba = Vec::with_capacity(32 * 32 * 4);
    for p in pixmap.pixels() {
        let a = p.alpha();
        if a == 0 {
            rgba.extend_from_slice(&[0, 0, 0, 0]);
        } else if a == 255 {
            rgba.extend_from_slice(&[p.red(), p.green(), p.blue(), 255]);
        } else {
            let af = f32::from(a) / 255.0;
            let unpre = |c: u8| ((f32::from(c) / af).round().clamp(0.0, 255.0)) as u8;
            rgba.extend_from_slice(&[unpre(p.red()), unpre(p.green()), unpre(p.blue()), a]);
        }
    }
    Some(rgba)
}

fn hex_path(cx: f32, cy: f32, hw: f32, hh: f32) -> Option<tiny_skia::Path> {
    let xi = hw * 0.56;
    let mut pb = PathBuilder::new();
    pb.move_to(cx - xi, cy - hh);
    pb.line_to(cx + xi, cy - hh);
    pb.line_to(cx + hw, cy);
    pb.line_to(cx + xi, cy + hh);
    pb.line_to(cx - xi, cy + hh);
    pb.line_to(cx - hw, cy);
    pb.close();
    pb.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_icon_rgba_is_32x32_with_opaque_center_and_transparent_corners() {
        let rgba = build_tray_rgba_32().unwrap();
        assert_eq!(rgba.len(), 32 * 32 * 4);

        let alpha_at = |x: usize, y: usize| rgba[(y * 32 + x) * 4 + 3];
        for (x, y) in [(0, 0), (31, 0), (0, 31), (31, 31)] {
            assert_eq!(alpha_at(x, y), 0, "corner ({x},{y}) must be transparent");
        }
        // Center pixel lies inside the opaque Midnight Abyss visor.
        assert_eq!(alpha_at(16, 16), 255);
        // Upper body rim pixel is opaque Aurora Mint.
        assert_eq!(alpha_at(16, 6), 255);
    }
}
