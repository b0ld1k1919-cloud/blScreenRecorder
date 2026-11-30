use crate::Error;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub fps: u32,
    pub scale: u32,
    pub cursor: bool,
    pub sys: bool,
    pub mic: bool,
    pub sys_dev: String,
    pub mic_dev: String,
    pub container: String,
    pub vcodec: String,
    pub preset: String,
    pub crf: u32,
    pub acodec: String,
    pub bitrate: u32,
    pub name: String,
    pub folder: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            fps: 30,
            scale: 100,
            cursor: true,
            sys: true,
            mic: false,
            sys_dev: "@DEFAULT_MONITOR@".into(),
            mic_dev: "default".into(),
            container: "MP4".into(),
            vcodec: "H.264".into(),
            preset: "superfast".into(),
            crf: 23,
            acodec: "AAC".into(),
            bitrate: 192,
            name: "запись".into(),
            folder: "~/Videos".into(),
        }
    }
}

/// Откуда берётся картинка.
#[derive(Clone, Debug)]
pub enum Video {
    /// Прямой захват прямоугольника экрана X11.
    X11 { display: String, x: i32, y: i32, width: u32, height: u32 },
    /// Сырые кадры через стандартный ввод (Wayland, PipeWire).
    Pipe { pixel_format: String, width: u32, height: u32 },
}

pub fn extension(container: &str) -> Result<&'static str, Error> {
    Ok(match container {
        "MP4" => "mp4",
        "MKV" => "mkv",
        "WebM" => "webm",
        "MOV" => "mov",
        other => return Err(Error::new("bad_container", other)),
    })
}

fn check_compatible(s: &Settings) -> Result<(), Error> {
    let audio = s.sys || s.mic;
    let bad = match s.container.as_str() {
        "WebM" => !matches!(s.vcodec.as_str(), "VP9" | "AV1") || (audio && !matches!(s.acodec.as_str(), "Opus" | "Vorbis")),
        "MP4" => audio && s.acodec == "Vorbis",
        "MOV" => matches!(s.vcodec.as_str(), "VP9" | "AV1") || (audio && matches!(s.acodec.as_str(), "Vorbis" | "Opus" | "FLAC")),
        _ => false,
    };
    if bad {
        return Err(Error::new("incompatible", format!("{} + {} + {}", s.container, s.vcodec, s.acodec)));
    }
    Ok(())
}

fn push(args: &mut Vec<String>, items: &[&str]) {
    args.extend(items.iter().map(|s| s.to_string()));
}

/// Аргументы FFmpeg для одной части записи.
pub fn build_args(s: &Settings, video: &Video, output: &str) -> Result<Vec<String>, Error> {
    check_compatible(s)?;
    extension(&s.container)?;
    if !(1..=240).contains(&s.fps) || !(10..=100).contains(&s.scale) || s.crf > 51 {
        return Err(Error::new("bad_value", "fps, scale, crf"));
    }
    let mut a = Vec::new();
    push(&mut a, &["-hide_banner", "-loglevel", "warning", "-nostdin", "-y", "-progress", "pipe:1", "-stats_period", "0.5"]);
    let vaapi = s.vcodec == "H.264 VAAPI";
    if vaapi {
        push(&mut a, &["-vaapi_device", "/dev/dri/renderD128"]);
    }
    let fps = s.fps.to_string();
    // Очередь короткая: несжатые кадры по 5 МБ иначе копятся в памяти и тормозят компьютер.
    push(&mut a, &["-thread_queue_size", "32"]);
    match video {
        Video::X11 { display, x, y, width, height } => {
            push(&mut a, &["-f", "x11grab", "-framerate", &fps, "-draw_mouse", if s.cursor { "1" } else { "0" }]);
            if *width < 16 || *height < 16 {
                return Err(Error::new("area_small", format!("{width}x{height}")));
            }
            push(&mut a, &["-video_size", &format!("{width}x{height}"), "-i", &format!("{display}+{x},{y}")]);
        }
        Video::Pipe { pixel_format, width, height } => push(&mut a, &[
            "-f", "rawvideo", "-pixel_format", pixel_format, "-video_size", &format!("{width}x{height}"),
            "-framerate", &fps, "-i", "pipe:0",
        ]),
    }

    let devices: Vec<&str> = [(s.sys, &s.sys_dev), (s.mic, &s.mic_dev)].iter().filter(|d| d.0).map(|d| d.1.as_str()).collect();
    for device in &devices {
        push(&mut a, &["-thread_queue_size", "1024", "-f", "pulse", "-i", device]);
    }
    push(&mut a, &["-map", if devices.len() == 2 { "0:v" } else { "0:v:0" }]);
    match devices.len() {
        0 => {}
        1 => push(&mut a, &["-map", "1:a"]),
        _ => push(&mut a, &["-filter_complex", "[1:a][2:a]amix=inputs=2:duration=longest:normalize=0[mix]", "-map", "[mix]"]),
    }

    // Стороны кадра должны быть чётными, иначе H.264 не запустится.
    let k = f64::from(s.scale) / 100.0;
    let mut filter = format!("scale=trunc(iw*{k}/2)*2:trunc(ih*{k}/2)*2");
    filter.push_str(if vaapi { ",format=nv12,hwupload" } else { ",format=yuv420p" });
    push(&mut a, &["-vf", &filter, "-r", &fps]);

    let crf = s.crf.to_string();
    let speed = ["ultrafast", "superfast", "veryfast", "medium", "slow"].iter().position(|p| *p == s.preset)
        .ok_or_else(|| Error::new("bad_value", &s.preset))?;
    match s.vcodec.as_str() {
        "H.264" => push(&mut a, &["-c:v", "libx264", "-preset", &s.preset, "-crf", &crf]),
        "H.265" => push(&mut a, &["-c:v", "libx265", "-preset", &s.preset, "-crf", &crf]),
        "VP9" => push(&mut a, &["-c:v", "libvpx-vp9", "-deadline", "realtime", "-cpu-used", ["8", "7", "6", "5", "4"][speed], "-row-mt", "1", "-crf", &crf, "-b:v", "0"]),
        "AV1" => push(&mut a, &["-c:v", "libsvtav1", "-preset", ["12", "11", "10", "8", "6"][speed], "-crf", &crf]),
        "H.264 VAAPI" => push(&mut a, &["-c:v", "h264_vaapi", "-qp", &crf]),
        "H.264 NVENC" => push(&mut a, &["-c:v", "h264_nvenc", "-preset", ["p1", "p2", "p3", "p4", "p6"][speed], "-cq", &crf]),
        other => return Err(Error::new("bad_value", other)),
    }
    if !devices.is_empty() {
        let codec = match s.acodec.as_str() {
            "AAC" => "aac",
            "Opus" => "libopus",
            "Vorbis" => "libvorbis",
            "MP3" => "libmp3lame",
            "FLAC" => "flac",
            other => return Err(Error::new("bad_value", other)),
        };
        push(&mut a, &["-c:a", codec, "-ar", "48000"]);
        if codec != "flac" {
            push(&mut a, &["-b:a", &format!("{}k", s.bitrate)]);
        }
    }
    // Кадры из канала заканчиваются раньше звука: обрываем по картинке.
    if matches!(video, Video::Pipe { .. }) {
        push(&mut a, &["-shortest"]);
    }
    a.push(output.to_string());
    Ok(a)
}
