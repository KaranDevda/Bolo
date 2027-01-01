//! The small floating window. It never takes keyboard focus from the app being used.

use std::error::Error;
use tauri::{
    Emitter, LogicalPosition, LogicalSize, Manager, Monitor, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, WindowEvent,
};

const SIZE: (f64, f64) = (240.0, 64.0);
const MAX: (f64, f64) = (460.0, 720.0);
/// Nearer to the menu bar than this, it hangs from it.
const SNAP: f64 = 14.0;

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
        let (at, width) = work_area(&monitor);
        window.set_position(LogicalPosition::new(at.x + (width - SIZE.0) / 2.0, at.y))?;
    }
    window.show()?;
    let moved = window.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Moved(_) = event {
            let _ = moved.emit("companion-docked", docked(&moved).unwrap_or(false));
        }
    });
    Ok(())
}

/// The top left corner and width of the space below the menu bar.
fn work_area(monitor: &Monitor) -> (LogicalPosition<f64>, f64) {
    let (scale, area) = (monitor.scale_factor(), monitor.work_area());
    (area.position.to_logical(scale), area.size.to_logical::<f64>(scale).width)
}

/// Whether it is touching the menu bar of the screen it is on.
fn docked(window: &WebviewWindow) -> tauri::Result<bool> {
    let Some(monitor) = window.current_monitor()? else { return Ok(false) };
    let y = window.outer_position()?.to_logical::<f64>(window.scale_factor()?).y;
    Ok((y - work_area(&monitor).0.y).abs() < SNAP)
}

/// Fits the window to its content, growing downwards from where the user put it.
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
            if docked(&window)? {
                window.current_monitor()?.map_or(at.y, |m| work_area(&m).0.y)
            } else {
                at.y
            },
        ))
    };
    resize().map_err(|e| e.to_string())
}
