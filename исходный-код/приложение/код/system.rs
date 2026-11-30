//! Сведения о системе: экраны, звуковые устройства, снимок экрана, выбор окна.
use base64::Engine;
use blscreen_core::{ffmpeg, host_command, Error, Video};
use serde::Serialize;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Serialize)]
pub struct Monitor {
    name: String,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

#[derive(Serialize)]
pub struct Device {
    id: String,
    label: String,
}

#[derive(Serialize)]
pub struct Info {
    wayland: bool,
    monitors: Vec<Monitor>,
    outputs: Vec<Device>,
    inputs: Vec<Device>,
    folder: String,
    missing: Vec<&'static str>,
    install_command: String,
}

#[derive(Serialize)]
pub struct Picked {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

pub fn is_wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some() || std::env::var("XDG_SESSION_TYPE").is_ok_and(|v| v == "wayland")
}

pub fn state_file(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("state.json"))
}

fn devices() -> (Vec<Device>, Vec<Device>) {
    let mut outputs = vec![Device { id: "@DEFAULT_MONITOR@".into(), label: "default".into() }];
    let mut inputs = vec![Device { id: "default".into(), label: "default".into() }];
    let list = host_command("pactl").args(["-f", "json", "list", "sources"]).env("LC_ALL", "C.UTF-8").output();
    let sources = list.ok().and_then(|o| serde_json::from_slice::<Vec<serde_json::Value>>(&o.stdout).ok()).unwrap_or_default();
    for source in sources {
        let Some(id) = source["name"].as_str() else { continue };
        let label = source["description"].as_str().unwrap_or(id).to_string();
        let device = Device { id: id.to_string(), label };
        if id.ends_with(".monitor") { outputs.push(device) } else { inputs.push(device) }
    }
    (outputs, inputs)
}

pub fn info(app: &AppHandle) -> Info {
    let monitors = app.available_monitors().unwrap_or_default().iter().enumerate().map(|(i, m)| Monitor {
        name: m.name().cloned().unwrap_or_else(|| format!("{}", i + 1)),
        x: m.position().x,
        y: m.position().y,
        width: m.size().width,
        height: m.size().height,
    }).collect();
    let (outputs, inputs) = devices();
    let folder = app.path().video_dir().or_else(|_| app.path().home_dir()).map(|p| p.display().to_string()).unwrap_or_else(|_| "~".into());
    let wayland = is_wayland();
    let missing = crate::deps::missing(wayland);
    let install_command = crate::deps::command_line(&missing);
    Info { wayland, monitors, outputs, inputs, folder, missing, install_command }
}

/// Один кадр в JPEG для предпросмотра и выбора области.
pub fn screenshot(video: Video, width: u32) -> Result<String, Error> {
    let Video::X11 { display, x, y, width: w, height: h } = video else {
        return Err(Error::new("preview", "x11 only"));
    };
    let mut cmd = ffmpeg();
    cmd.args(["-hide_banner", "-loglevel", "error", "-nostdin", "-f", "x11grab", "-draw_mouse", "0"]);
    cmd.args(["-video_size", &format!("{w}x{h}"), "-i", &format!("{display}+{x},{y}")]);
    let scale = format!("scale='min({width},iw)':-2");
    let out = cmd.args(["-frames:v", "1", "-vf", &scale, "-q:v", "5", "-f", "image2pipe", "-c:v", "mjpeg", "-"])
        .output().map_err(|e| Error::new("no_ffmpeg", e))?;
    if out.stdout.is_empty() {
        return Err(Error::new("preview", String::from_utf8_lossy(&out.stderr)));
    }
    Ok(format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(out.stdout)))
}

/// Кодировщики видеокарты, которые действительно запускаются на этом компьютере.
pub fn hardware_encoders() -> Vec<&'static str> {
    let works = |before: &[&str], after: &[&str]| {
        ffmpeg()
            .args(["-hide_banner", "-loglevel", "quiet", "-nostdin"])
            .args(before)
            .args(["-f", "lavfi", "-i", "color=size=640x360:rate=30", "-frames:v", "5"])
            .args(after)
            .args(["-f", "null", "-"])
            .status()
            .is_ok_and(|s| s.success())
    };
    let mut found = Vec::new();
    if works(&["-vaapi_device", "/dev/dri/renderD128"], &["-vf", "format=nv12,hwupload", "-c:v", "h264_vaapi"]) {
        found.push("H.264 VAAPI");
    }
    if works(&[], &["-pix_fmt", "yuv420p", "-c:v", "h264_nvenc"]) {
        found.push("H.264 NVENC");
    }
    found
}

fn xwininfo(args: &[&str]) -> Result<String, Error> {
    let out = host_command("xwininfo").args(args).env("LC_ALL", "C").output().map_err(|e| Error::new("no_xwininfo", e))?;
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn number(text: &str, name: &str) -> Option<i32> {
    text.lines().find_map(|l| l.trim().strip_prefix(name)).and_then(|v| v.split_whitespace().next()?.parse().ok())
}

/// Часть окна, которая помещается на экране, с чётными сторонами.
fn visible(window: [i32; 4], screen: (i32, i32)) -> Option<Picked> {
    let [x, y, w, h] = window;
    let (left, top) = (x.max(0), y.max(0));
    let width = ((x + w).min(screen.0) - left) / 2 * 2;
    let height = ((y + h).min(screen.1) - top) / 2 * 2;
    (width >= 16 && height >= 16).then_some(Picked { x: left, y: top, width: width as u32, height: height as u32 })
}

/// Ждёт щелчка по окну (программа xwininfo) и берёт его прямоугольник.
pub fn pick_window() -> Result<Picked, Error> {
    let win = xwininfo(&[])?;
    let root = xwininfo(&["-root"])?;
    let parsed = (|| {
        let rect = [
            number(&win, "Absolute upper-left X:")?,
            number(&win, "Absolute upper-left Y:")?,
            number(&win, "Width:")?,
            number(&win, "Height:")?,
        ];
        visible(rect, (number(&root, "Width:")?, number(&root, "Height:")?))
    })();
    parsed.ok_or_else(|| Error::new("pick_failed", "xwininfo"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_is_clipped_to_screen() {
        let p = visible([-10, 850, 301, 200], (1440, 900)).unwrap();
        assert_eq!((p.x, p.y, p.width, p.height), (0, 850, 290, 50));
        assert!(visible([2000, 0, 100, 100], (1440, 900)).is_none());
    }

    #[test]
    fn xwininfo_numbers_are_read() {
        assert_eq!(number("  Absolute upper-left X:  -4\n  Width: 80", "Absolute upper-left X:"), Some(-4));
        assert_eq!(number("nothing", "Width:"), None);
    }
}
