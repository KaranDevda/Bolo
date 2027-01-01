//! The desktop shell: windows, hotkeys, menu bar. Decides nothing about what the agent may do.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod companion;

use base64::{Engine, prelude::BASE64_STANDARD as BASE64};
use bolo_core::audio::{AudioDevices, SystemMic, SystemSpeaker, devices};
use bolo_core::contract::Snapshot;
use bolo_core::engine::{Handle, Parts, start};
use bolo_core::gateway::{GatewayConfig, launch};
use bolo_core::settings::{Mode, Settings};
use bolo_core::stop::StopController;
use bolo_platform::{AppStatus, Native, Platform};
use bolo_policy::AppRef;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

/// Held to talk.
const TALK: (Modifiers, Code, &str) =
    (Modifiers::CONTROL.union(Modifiers::ALT), Code::Space, "Control Option Space");
const STOP: (Modifiers, Code, &str) =
    (Modifiers::CONTROL.union(Modifiers::ALT), Code::Escape, "Control Option Esc");

const MODE: (Modifiers, Code, &str) =
    (Modifiers::CONTROL.union(Modifiers::ALT), Code::KeyM, "Control Option M");

/// An app the product means to work with, from `adapters/apps.json`.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Listed {
    bundle_id: String,
    name: String,
}

/// What is true of it on this Mac right now.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    bundle_id: String,
    installed: bool,
    running: bool,
    /// A `data:` address.
    icon: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Brand {
    display_name: String,
}

/// Facts about the shell that the interface shows.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Shell {
    talk_key: &'static str,
    stop_key: &'static str,
    mode_key: &'static str,
    /// Keys another app has already taken.
    unavailable_keys: Vec<&'static str>,
    version: String,
}

#[tauri::command]
fn snapshot(core: State<Handle>) -> Snapshot {
    core.snapshot()
}
#[tauri::command]
fn talk(core: State<Handle>) {
    core.talk();
}
#[tauri::command]
fn release(core: State<Handle>) {
    core.release();
}
#[tauri::command]
fn stop(core: State<Handle>) {
    core.stop();
}
#[tauri::command]
fn dismiss(core: State<Handle>) {
    core.dismiss();
}
#[tauri::command]
fn ask(core: State<Handle>, text: &str) {
    core.ask(text);
}
#[tauri::command]
fn sample_voice(core: State<Handle>) {
    core.sample_voice();
}
/// Runs only from a Copy button.
#[tauri::command(async)]
fn copy_text(text: &str) -> Result<(), String> {
    bolo_platform::copy_text(text).map_err(|e| e.to_string())
}
#[tauri::command(async)]
fn apps() -> Vec<AppInfo> {
    let listed: Vec<Listed> = serde_json::from_str(include_str!("../../../adapters/apps.json"))
        .expect("apps.json is valid");
    let installed = Native.installed_apps();
    std::thread::scope(|threads| {
        let found: Vec<_> = listed
            .into_iter()
            .map(|app| {
                let installed = installed.iter().any(|i| i.bundle_id == app.bundle_id);
                threads.spawn(move || {
                    let id = app.bundle_id.clone();
                    let app = AppRef { bundle_id: app.bundle_id, name: app.name };
                    let running = Native.app_status(&app).is_ok_and(|s| s != AppStatus::NotRunning);
                    let icon = installed.then(|| bolo_platform::app_icon_png(&id)).flatten();
                    let icon =
                        icon.map(|png| format!("data:image/png;base64,{}", BASE64.encode(png)));
                    AppInfo { bundle_id: id, installed, running, icon }
                })
            })
            .collect();
        found.into_iter().filter_map(|t| t.join().ok()).collect()
    })
}
#[tauri::command]
fn change_settings(core: State<Handle>, settings: Settings) {
    core.change_settings(settings);
}
#[tauri::command(async)]
fn audio_devices() -> AudioDevices {
    devices()
}
#[tauri::command]
fn shell(shell: State<Shell>) -> Shell {
    shell.inner().clone()
}
#[tauri::command]
fn show_main(app: AppHandle) {
    reveal_main(&app);
}
/// Opens the one settings page that fixes a silent microphone. Takes no input from the page.
#[tauri::command(async)]
fn open_microphone_settings() -> Result<(), String> {
    std::process::Command::new("/usr/bin/open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone")
        .status()
        .map(drop)
        .map_err(|e| e.to_string())
}

fn switch_mode(core: &Handle) {
    let mut settings = core.snapshot().settings;
    settings.mode = match settings.mode {
        Mode::Agent => Mode::Dictation,
        Mode::Dictation => Mode::Agent,
    };
    core.change_settings(settings);
}

fn reveal_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn main() {
    let brand: Brand =
        serde_json::from_str(include_str!("../../../brand.json")).expect("brand.json is valid");
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| reveal_main(app)))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            snapshot,
            talk,
            release,
            stop,
            dismiss,
            change_settings,
            ask,
            sample_voice,
            copy_text,
            apps,
            audio_devices,
            shell,
            show_main,
            open_microphone_settings,
            companion::resize_companion,
        ])
        .setup(move |app| setup(app, &brand.display_name))
        .build(tauri::generate_context!())
        .expect("the app could not start");
    app.run(|app, event| {
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen { .. } = event {
            reveal_main(app);
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (app, event);
    });
}

fn setup(app: &mut tauri::App, name: &str) -> Result<(), Box<dyn Error>> {
    let core = start_core(app.handle())?;
    app.manage(core.clone());

    let mut unavailable_keys = Vec::new();
    for (key, pressed, released) in [
        (TALK, Handle::talk as fn(&Handle), Some(Handle::release as fn(&Handle))),
        (STOP, Handle::stop, None),
        (MODE, switch_mode, None),
    ] {
        let (core, (modifiers, code, label)) = (core.clone(), key);
        let registered = app.global_shortcut().on_shortcut(
            Shortcut::new(Some(modifiers), code),
            move |_, _, event| match (event.state(), released) {
                (ShortcutState::Pressed, _) => pressed(&core),
                (ShortcutState::Released, Some(released)) => released(&core),
                _ => {}
            },
        );
        if registered.is_err() {
            unavailable_keys.push(label);
        }
    }
    app.manage(Shell {
        talk_key: TALK.2,
        stop_key: STOP.2,
        mode_key: MODE.2,
        unavailable_keys,
        version: app.package_info().version.to_string(),
    });

    let main = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title(name)
        .inner_size(1080.0, 760.0)
        .min_inner_size(640.0, 480.0)
        .build()?;
    let window = main.clone();
    main.on_window_event(move |event| {
        // The companion and the hotkeys keep working. Quit is in the menu bar.
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            let _ = window.hide();
        }
    });
    companion::open(app)?;
    menu_bar(app, name, core)
}

fn start_core(app: &AppHandle) -> Result<Handle, Box<dyn Error>> {
    let data_dir = app.path().app_data_dir()?;
    std::fs::create_dir_all(&data_dir)?;
    let stop = StopController::default();
    let emitter = app.clone();
    Ok(tauri::async_runtime::block_on(async move {
        let (events, speech_events) = tokio::sync::mpsc::unbounded_channel();
        start(Parts {
            platform: Arc::new(Native),
            microphone: Box::<SystemMic>::default(),
            speaker: Box::new(SystemSpeaker::new(stop.gate.clone())),
            stop,
            speech: launch(GatewayConfig::from_env(), events),
            speech_events,
            data_dir,
            emit: Box::new(move |event| {
                let _ = emitter.emit("core", event);
            }),
        })
    }))
}

/// Stop lives here as well, in case another app is holding the keyboard.
fn menu_bar(app: &mut tauri::App, name: &str, core: Handle) -> Result<(), Box<dyn Error>> {
    let item = |id, text: &str| MenuItem::with_id(app, id, text, true, None::<&str>);
    let menu = Menu::with_items(
        app,
        &[
            &item("stop", "Stop everything")?,
            &item("show", &format!("Show {name}"))?,
            &PredefinedMenuItem::separator(app)?,
            &item("quit", &format!("Quit {name}"))?,
        ],
    )?;
    TrayIconBuilder::new()
        .icon_templated(tauri::include_image!("icons/menu-bar.png"))
        .tooltip(name)
        .menu(&menu)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "stop" => core.stop(),
            "show" => reveal_main(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}
