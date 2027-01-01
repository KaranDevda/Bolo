//! The small floating window. It never takes keyboard focus from the app being used.

use std::error::Error;
use tauri::{
    LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

const SIZE: (f64, f64) = (376.0, 88.0);
const MAX: (f64, f64) = (420.0, 640.0);
const ABOVE_DOCK: f64 = 12.0;

pub fn open(app: &tauri::App) -> Result<(), Box<dyn Error>> {
    let window =
        WebviewWindowBuilder::new(app, "companion", WebviewUrl::App("companion.html".into()))
            .title("Companion")
            .inner_size(SIZE.0, SIZE.1)
            .transparent(true)
            .decorations(false)
            .shadow(false)
            .resizable(false)
            .always_on_top(true)
            .visible_on_all_workspaces(true)
            .skip_taskbar(true)
            .focused(false)
            .focusable(false)
            .accept_first_mouse(true)
            .visible(false)
            .build()?;
    if let Some(monitor) = app.primary_monitor()? {
        let (scale, area) = (monitor.scale_factor(), monitor.work_area());
        let (at, size) =
            (area.position.to_logical::<f64>(scale), area.size.to_logical::<f64>(scale));
        window.set_position(LogicalPosition::new(
            at.x + (size.width - SIZE.0) / 2.0,
            at.y + size.height - SIZE.1 - ABOVE_DOCK,
        ))?;
    }
    window.show()?;
    Ok(())
}

/// Fits the window to its content, growing upwards from where the user put it.
#[tauri::command]
pub fn resize_companion(window: WebviewWindow, width: f64, height: f64) -> Result<(), String> {
    let Some(window) = window.app_handle().get_webview_window("companion").filter(|w| *w == window)
    else {
        return Err("only the companion can resize itself".into());
    };
    let (width, height) = (width.clamp(64.0, MAX.0), height.clamp(48.0, MAX.1));
    let resize = || -> tauri::Result<()> {
        let scale = window.scale_factor()?;
        let at = window.outer_position()?.to_logical::<f64>(scale);
        let old = window.outer_size()?.to_logical::<f64>(scale);
        window.set_size(LogicalSize::new(width, height))?;
        window.set_position(LogicalPosition::new(
            at.x + (old.width - width) / 2.0,
            at.y + old.height - height,
        ))
    };
    resize().map_err(|e| e.to_string())
}
