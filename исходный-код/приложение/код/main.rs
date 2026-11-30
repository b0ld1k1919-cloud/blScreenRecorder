// blScreen: окно приложения и команды, которые вызывает интерфейс.
mod deps;
mod menu;
mod system;
mod wayland;

use blscreen_core::{output_path, Error, Session, Settings, Stats, Video};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

#[derive(Default)]
struct Recorder {
    session: Option<Session>,
    capture: Option<wayland::Capture>,
    starting: bool,
}

#[derive(Default)]
struct App {
    recorder: Mutex<Recorder>,
}

impl App {
    fn lock(&self) -> std::sync::MutexGuard<'_, Recorder> {
        self.recorder.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[derive(Serialize)]
struct Failure {
    code: &'static str,
    detail: String,
}

impl From<Error> for Failure {
    fn from(e: Error) -> Self {
        Self { code: e.code, detail: e.detail }
    }
}

/// Прямоугольник экрана, выбранный в интерфейсе (только X11).
#[derive(Deserialize, Clone, Copy)]
struct Target {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

fn x11_video(t: Target) -> Video {
    let display = std::env::var("DISPLAY").unwrap_or_else(|_| ":0".into());
    Video::X11 { display, x: t.x, y: t.y, width: t.width, height: t.height }
}

#[tauri::command]
fn system_info(app: AppHandle) -> system::Info {
    system::info(&app)
}

#[tauri::command(async)]
fn hardware_encoders() -> Vec<&'static str> {
    system::hardware_encoders()
}

#[tauri::command(async)]
fn install_missing() -> Result<(), Failure> {
    Ok(deps::install(system::is_wayland())?)
}

#[tauri::command]
fn load_state(app: AppHandle) -> String {
    let Some(path) = system::state_file(&app) else { return String::new() };
    // Папка настроек версии, которая называлась blScreenRecorder.
    let old = app.path().config_dir().ok().map(|d| d.join("io.github.b0ld1k1919.blscreenrecorder/state.json"));
    std::fs::read_to_string(path).ok().or_else(|| old.and_then(|p| std::fs::read_to_string(p).ok())).unwrap_or_default()
}

#[tauri::command]
fn save_state(app: AppHandle, json: String) -> Result<(), Failure> {
    let fail = |e: std::io::Error| Failure { code: "save_state", detail: e.to_string() };
    if json.len() > 200_000 || serde_json::from_str::<serde_json::Value>(&json).is_err() {
        return Err(Failure { code: "save_state", detail: "bad data".into() });
    }
    let path = system::state_file(&app).ok_or(Failure { code: "save_state", detail: "no folder".into() })?;
    let temp = path.with_extension("tmp");
    std::fs::create_dir_all(path.parent().unwrap_or(&path)).map_err(fail)?;
    std::fs::write(&temp, json).map_err(fail)?;
    std::fs::rename(temp, path).map_err(fail)
}

#[tauri::command(async)]
fn preview(target: Target, width: u32) -> Result<String, Failure> {
    Ok(system::screenshot(x11_video(target), width.clamp(160, 7680))?)
}

#[tauri::command(async)]
fn pick_window() -> Result<system::Picked, Failure> {
    Ok(system::pick_window()?)
}

/// Открывает полноэкранное окно, в котором мышью выделяют область.
#[tauri::command(async)]
fn open_area(app: AppHandle, x: i32, y: i32, width: u32, height: u32) -> Result<(), Failure> {
    let fail = |e: tauri::Error| Failure { code: "area", detail: e.to_string() };
    if app.get_webview_window("area").is_some() {
        return Ok(());
    }
    let url = format!("area.html#{x},{y},{width},{height}");
    let window = WebviewWindowBuilder::new(&app, "area", WebviewUrl::App(url.into()))
        .title("blScreen")
        .decorations(false)
        .always_on_top(true)
        .visible(false)
        .build()
        .map_err(fail)?;
    window.set_position(tauri::PhysicalPosition::new(x, y)).map_err(fail)?;
    window.set_fullscreen(true).map_err(fail)?;
    window.show().map_err(fail)?;
    window.set_focus().map_err(fail)
}

#[tauri::command]
fn area_done(app: AppHandle, area: Option<[i32; 4]>) {
    if let Some(window) = app.get_webview_window("area") {
        let _ = window.close();
    }
    let _ = app.emit("area", area);
}

#[tauri::command(async)]
fn choose_folder(app: AppHandle) -> Option<String> {
    app.dialog().file().blocking_pick_folder().and_then(|p| p.into_path().ok()).map(|p| p.display().to_string())
}

#[tauri::command]
async fn start(app: AppHandle, state: State<'_, App>, settings: Settings, target: Option<Target>, stamp: String) -> Result<String, Failure> {
    {
        let mut r = state.lock();
        if r.session.is_some() || r.starting {
            return Err(Failure { code: "busy", detail: String::new() });
        }
        r.starting = true;
    }
    let result = begin(&app, settings, target, stamp).await;
    let mut r = state.lock();
    r.starting = false;
    let (session, capture, output) = result?;
    r.session = Some(session);
    r.capture = capture;
    Ok(output)
}

async fn begin(app: &AppHandle, settings: Settings, target: Option<Target>, stamp: String) -> Result<(Session, Option<wayland::Capture>, String), Error> {
    let home = app.path().home_dir().map_err(|e| Error::new("bad_folder", e))?;
    let stamp: String = stamp.chars().filter(|c| c.is_ascii_digit() || "-_".contains(*c)).take(24).collect();
    let output = output_path(&settings, &home, &stamp)?;
    let shown = output.display().to_string();
    if system::is_wayland() {
        let capture = wayland::Capture::open(settings.cursor).await?;
        let video = Video::Pipe { pixel_format: capture.pixel_format.clone(), width: capture.width, height: capture.height };
        let fps = settings.fps;
        match Session::start(settings, video, output) {
            Ok(session) => {
                capture.feed(session.sink(), fps);
                Ok((session, Some(capture), shown))
            }
            Err(e) => {
                capture.close().await;
                Err(e)
            }
        }
    } else {
        let target = target.ok_or_else(|| Error::new("bad_value", "target"))?;
        Ok((Session::start(settings, x11_video(target), output)?, None, shown))
    }
}

#[tauri::command(async)]
fn pause(state: State<'_, App>) {
    if let Some(s) = state.lock().session.as_mut() {
        s.pause();
    }
}

#[tauri::command(async)]
fn resume(state: State<'_, App>) -> Result<(), Failure> {
    if let Some(s) = state.lock().session.as_mut() {
        s.resume()?;
    }
    Ok(())
}

#[tauri::command(async)]
fn stats(state: State<'_, App>) -> Option<Stats> {
    state.lock().session.as_mut().map(Session::stats)
}

fn take(app: &App) -> (Option<Session>, Option<wayland::Capture>) {
    let mut r = app.lock();
    (r.session.take(), r.capture.take())
}

#[tauri::command]
async fn stop(state: State<'_, App>) -> Result<String, Failure> {
    let (session, capture) = take(&state);
    let session = session.ok_or(Failure { code: "empty", detail: String::new() })?;
    let result = session.stop();
    if let Some(c) = capture {
        c.close().await;
    }
    Ok(result?.display().to_string())
}

#[tauri::command]
async fn discard(state: State<'_, App>) -> Result<(), Failure> {
    let (session, capture) = take(&state);
    if let Some(s) = session {
        s.discard();
    }
    if let Some(c) = capture {
        c.close().await;
    }
    Ok(())
}

fn shortcuts() -> [Shortcut; 2] {
    let keys = Some(Modifiers::CONTROL | Modifiers::ALT);
    [Shortcut::new(keys, Code::KeyR), Shortcut::new(keys, Code::KeyS)]
}

#[tauri::command]
fn set_hotkeys(app: AppHandle, enabled: bool) -> Result<(), Failure> {
    let manager = app.global_shortcut();
    let fail = |e: tauri_plugin_global_shortcut::Error| Failure { code: "hotkeys", detail: e.to_string() };
    manager.unregister_all().map_err(fail)?;
    if enabled {
        for shortcut in shortcuts() {
            manager.register(shortcut).map_err(fail)?;
        }
    }
    Ok(())
}

fn main() {
    // WebKitGTK на части видеокарт (NVIDIA) с DMA-BUF показывает пустое окно.
    // На остальных картах ускорение остаётся включённым.
    let nvidia = std::path::Path::new("/proc/driver/nvidia/version").exists();
    if nvidia && std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    menu::register();
    tauri::Builder::default()
        .manage(App::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new()
            .with_handler(|app, shortcut, event| {
                if event.state() == ShortcutState::Pressed {
                    let action = if *shortcut == shortcuts()[0] { "toggle" } else { "stop" };
                    let _ = app.emit("hotkey", action);
                }
            })
            .build())
        .invoke_handler(tauri::generate_handler![
            system_info, hardware_encoders, install_missing, load_state, save_state, preview, pick_window, open_area, area_done,
            choose_folder, start, pause, resume, stats, stop, discard, set_hotkeys
        ])
        .on_window_event(|window, event| {
            // Закрытие окна во время записи сохраняет файл, а не теряет его.
            if window.label() == "main" && matches!(event, WindowEvent::CloseRequested { .. }) {
                if let (Some(session), _) = take(&window.state::<App>()) {
                    if let Err(e) = session.stop() {
                        eprintln!("blScreen: {e}");
                    }
                }
                window.app_handle().exit(0);
            }
        })
        .run(tauri::generate_context!())
        .expect("не удалось запустить blScreen");
}
