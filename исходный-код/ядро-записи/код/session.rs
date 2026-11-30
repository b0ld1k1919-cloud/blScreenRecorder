use crate::{build_args, extension, ffmpeg, Error, Settings, Video};
use serde::Serialize;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// Куда писать сырые кадры. Пока идёт пауза, внутри пусто.
pub type FrameSink = Arc<Mutex<Option<ChildStdin>>>;

#[derive(Clone, Copy, Default, Debug, Serialize)]
pub struct Stats {
    pub seconds: f64,
    pub bytes: u64,
    pub kbits: f64,
    pub fps: f64,
    pub dropped: u64,
    pub paused: bool,
    pub failed: bool,
}

/// Свободное имя файла: существующие записи никогда не перезаписываются.
pub fn output_path(s: &Settings, home: &Path, stamp: &str) -> Result<PathBuf, Error> {
    let folder = match s.folder.strip_prefix('~') {
        Some(rest) => home.join(rest.trim_start_matches('/')),
        None => PathBuf::from(&s.folder),
    };
    if !folder.is_absolute() {
        return Err(Error::new("bad_folder", &s.folder));
    }
    let name: String = s.name.chars().map(|c| if c == '/' || c.is_control() { '_' } else { c }).collect();
    let name = name.trim().trim_start_matches(['.', '-']);
    let base = format!("{}{}", if name.is_empty() { "record" } else { name }, stamp);
    let ext = extension(&s.container)?;
    let mut path = folder.join(format!("{base}.{ext}"));
    let mut n = 2;
    while path.exists() {
        path = folder.join(format!("{base}_{n}.{ext}"));
        n += 1;
    }
    Ok(path)
}

pub struct Session {
    settings: Settings,
    video: Video,
    output: PathBuf,
    parts_dir: PathBuf,
    parts: Vec<PathBuf>,
    child: Option<Child>,
    sink: FrameSink,
    live: Arc<Mutex<Stats>>,
    done: Stats,
}

impl Session {
    pub fn start(settings: Settings, video: Video, output: PathBuf) -> Result<Self, Error> {
        let folder = output.parent().ok_or_else(|| Error::new("bad_folder", output.display()))?;
        fs::create_dir_all(folder).map_err(|e| Error::new("bad_folder", e))?;
        let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
        let parts_dir = folder.join(format!(".blscreen-{unique}"));
        fs::create_dir(&parts_dir).map_err(|e| Error::new("bad_folder", e))?;
        let mut session = Self {
            settings, video, output, parts_dir,
            parts: Vec::new(), child: None, sink: Arc::default(), live: Arc::default(), done: Stats::default(),
        };
        if let Err(e) = session.begin_part() {
            let _ = fs::remove_dir_all(&session.parts_dir);
            return Err(e);
        }
        Ok(session)
    }

    pub fn sink(&self) -> FrameSink {
        self.sink.clone()
    }

    fn log(&self) -> PathBuf {
        self.parts_dir.join("ffmpeg.log")
    }

    fn log_tail(&self) -> String {
        let text = fs::read_to_string(self.log()).unwrap_or_default();
        let lines: Vec<&str> = text.lines().collect();
        lines[lines.len().saturating_sub(4)..].join("\n")
    }

    fn begin_part(&mut self) -> Result<(), Error> {
        let part = self.parts_dir.join(format!("part{:04}.mkv", self.parts.len()));
        let args = build_args(&self.settings, &self.video, &part.to_string_lossy())?;
        let log = fs::File::create(self.log()).map_err(|e| Error::new("bad_folder", e))?;
        let piped = matches!(self.video, Video::Pipe { .. });
        let mut child = ffmpeg().args(args)
            .stdin(if piped { Stdio::piped() } else { Stdio::null() })
            .stdout(Stdio::piped())
            .stderr(log)
            .spawn()
            .map_err(|e| Error::new("no_ffmpeg", e))?;
        *self.sink.lock().unwrap_or_else(|e| e.into_inner()) = child.stdin.take();

        let live = Arc::new(Mutex::new(Stats::default()));
        self.live = live.clone();
        if let Some(out) = child.stdout.take() {
            thread::spawn(move || {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    let Some((key, value)) = line.split_once('=') else { continue };
                    let value = value.trim().trim_end_matches("kbits/s");
                    let mut s = live.lock().unwrap_or_else(|e| e.into_inner());
                    match key {
                        "out_time_us" => s.seconds = value.parse::<f64>().map_or(s.seconds, |v| v.max(0.0) / 1e6),
                        "total_size" => s.bytes = value.parse().unwrap_or(s.bytes),
                        "bitrate" => s.kbits = value.parse().unwrap_or(s.kbits),
                        "fps" => s.fps = value.parse().unwrap_or(s.fps),
                        "drop_frames" => s.dropped = value.parse().unwrap_or(s.dropped),
                        _ => {}
                    }
                }
            });
        }
        // Неверное устройство или кодек: FFmpeg падает сразу, ловим это здесь.
        if !piped {
            thread::sleep(Duration::from_millis(400));
            if matches!(child.try_wait(), Ok(Some(status)) if !status.success()) {
                return Err(Error::new("ffmpeg_failed", self.log_tail()));
            }
        }
        self.parts.push(part);
        self.child = Some(child);
        Ok(())
    }

    fn end_part(&mut self) {
        let Some(mut child) = self.child.take() else { return };
        // SIGINT заставляет FFmpeg корректно дописать файл.
        unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGINT) };
        *self.sink.lock().unwrap_or_else(|e| e.into_inner()) = None;
        let deadline = Instant::now() + Duration::from_secs(10);
        while matches!(child.try_wait(), Ok(None)) {
            if Instant::now() > deadline {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
            thread::sleep(Duration::from_millis(30));
        }
        thread::sleep(Duration::from_millis(50));
        let s = *self.live.lock().unwrap_or_else(|e| e.into_inner());
        self.done.seconds += s.seconds;
        self.done.bytes += s.bytes;
        self.done.dropped += s.dropped;
        self.live = Arc::default();
    }

    pub fn pause(&mut self) {
        self.end_part();
    }

    pub fn resume(&mut self) -> Result<(), Error> {
        if self.child.is_none() {
            self.begin_part()?;
        }
        Ok(())
    }

    pub fn stats(&mut self) -> Stats {
        let s = *self.live.lock().unwrap_or_else(|e| e.into_inner());
        let failed = self.child.as_mut().is_some_and(|c| matches!(c.try_wait(), Ok(Some(_))));
        Stats {
            seconds: self.done.seconds + s.seconds,
            bytes: self.done.bytes + s.bytes,
            dropped: self.done.dropped + s.dropped,
            kbits: s.kbits,
            fps: s.fps,
            paused: self.child.is_none(),
            failed,
        }
    }

    /// Склеивает части в итоговый файл. При ошибке части остаются на диске.
    pub fn stop(mut self) -> Result<PathBuf, Error> {
        self.end_part();
        let good: Vec<&PathBuf> = self.parts.iter().filter(|p| fs::metadata(p).is_ok_and(|m| m.len() > 0)).collect();
        if good.is_empty() {
            let detail = self.log_tail();
            let _ = fs::remove_dir_all(&self.parts_dir);
            return Err(Error::new("empty", detail));
        }
        let list = self.parts_dir.join("list.txt");
        // Имена частей простые, поэтому в списке только имя файла, без пути.
        let text: String = good.iter().filter_map(|p| p.file_name()).map(|n| format!("file '{}'\n", n.to_string_lossy())).collect();
        fs::write(&list, text).map_err(|e| Error::new("join_failed", e))?;
        let mut cmd = ffmpeg();
        cmd.args(["-hide_banner", "-loglevel", "error", "-nostdin", "-n", "-f", "concat", "-i"]).arg(&list).args(["-map", "0", "-c", "copy"]);
        if matches!(self.settings.container.as_str(), "MP4" | "MOV") {
            cmd.args(["-movflags", "+faststart"]);
        }
        let result = cmd.arg(&self.output).output().map_err(|e| Error::new("no_ffmpeg", e))?;
        if !result.status.success() {
            return Err(Error::new("join_failed", format!("{}\n{}", self.parts_dir.display(), String::from_utf8_lossy(&result.stderr))));
        }
        let _ = fs::remove_dir_all(&self.parts_dir);
        Ok(self.output.clone())
    }

    pub fn discard(mut self) {
        self.end_part();
        let _ = fs::remove_dir_all(&self.parts_dir);
    }
}
