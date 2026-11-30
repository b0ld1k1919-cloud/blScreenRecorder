use blscreen_core::*;
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;

fn x11() -> Video {
    Video::X11 { display: ":0.0".into(), x: 0, y: 0, width: 640, height: 360 }
}

fn joined(s: &Settings) -> String {
    build_args(s, &x11(), "out.mkv").unwrap().join(" ")
}

#[test]
fn arguments_follow_settings() {
    let mut s = Settings::default();
    assert!(joined(&s).contains("-c:v libx264 -preset superfast -crf 23"));
    s.mic = true;
    assert!(joined(&s).contains("amix=inputs=2"));
    s.sys = false;
    s.mic = false;
    assert!(!joined(&s).contains("-c:a"));
}

#[test]
fn wrong_input_is_rejected() {
    let code = |s: Settings| build_args(&s, &x11(), "o").unwrap_err().code;
    assert_eq!(code(Settings { container: "WebM".into(), ..Default::default() }), "incompatible");
    assert_eq!(code(Settings { fps: 0, ..Default::default() }), "bad_value");
    assert_eq!(code(Settings { preset: "x".into(), ..Default::default() }), "bad_value");
    let tiny = Video::X11 { display: ":0".into(), x: 0, y: 0, width: 2, height: 2 };
    assert_eq!(build_args(&Settings::default(), &tiny, "o").unwrap_err().code, "area_small");
}

#[test]
fn file_name_is_safe_and_free() {
    let dir = std::env::temp_dir().join(format!("blscreen-name-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let s = Settings { name: "../../x".into(), folder: dir.to_string_lossy().into(), ..Default::default() };
    let first = output_path(&s, Path::new("/home/u"), "").unwrap();
    assert_eq!(first.parent().unwrap(), dir);
    std::fs::write(&first, "1").unwrap();
    assert_ne!(output_path(&s, Path::new("/home/u"), "").unwrap(), first);
    std::fs::remove_dir_all(dir).unwrap();
}

/// Настоящая запись экрана с паузой. Нужен X11: cargo test -- --ignored
#[test]
#[ignore]
fn real_recording_with_pause() {
    let dir = std::env::temp_dir().join(format!("blscreen-real-{}", std::process::id()));
    for (container, vcodec, acodec) in [("MP4", "H.264", "AAC"), ("WebM", "VP9", "Opus"), ("MKV", "AV1", "FLAC"), ("MOV", "H.265", "MP3")] {
        let s = Settings { container: container.into(), vcodec: vcodec.into(), acodec: acodec.into(), folder: dir.to_string_lossy().into(), ..Default::default() };
        let out = output_path(&s, Path::new("/"), "").unwrap();
        let mut r = Session::start(s, x11(), out).unwrap();
        sleep(Duration::from_secs(2));
        r.pause();
        sleep(Duration::from_secs(2));
        assert!(r.stats().paused);
        r.resume().unwrap();
        sleep(Duration::from_secs(2));
        let stats = r.stats();
        assert!(!stats.failed && stats.bytes > 0, "{stats:?}");
        let file = r.stop().unwrap();
        let probe = std::process::Command::new("ffprobe")
            .args(["-v", "error", "-show_entries", "format=duration:stream=codec_name,width,height", "-of", "compact"])
            .arg(&file).output().unwrap();
        println!("{container}: {}", String::from_utf8_lossy(&probe.stdout));
    }
    std::fs::remove_dir_all(dir).unwrap();
}
