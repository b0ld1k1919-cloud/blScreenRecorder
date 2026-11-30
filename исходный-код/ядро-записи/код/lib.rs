//! Ядро записи blScreen: управляет процессом FFmpeg.
//! Пауза устроена как у частей фильма: каждая часть пишется отдельно, в конце части склеиваются без перекодирования.
mod args;
mod session;

pub use args::{build_args, extension, Settings, Video};
pub use session::{output_path, FrameSink, Session, Stats};

/// Ошибка с коротким кодом: интерфейс переводит код на русский или английский.
#[derive(Debug)]
pub struct Error {
    pub code: &'static str,
    pub detail: String,
}

impl Error {
    pub fn new(code: &'static str, detail: impl ToString) -> Self {
        Self { code, detail: detail.to_string() }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl std::error::Error for Error {}

/// Системная программа. Внутри AppImage она не должна подхватывать библиотеки из образа.
pub fn host_command(program: impl AsRef<std::ffi::OsStr>) -> std::process::Command {
    let mut command = std::process::Command::new(program);
    if std::env::var_os("APPDIR").is_some() {
        for key in ["LD_LIBRARY_PATH", "LD_PRELOAD", "GTK_PATH", "GIO_MODULE_DIR", "GSETTINGS_SCHEMA_DIR"] {
            command.env_remove(key);
        }
    }
    command
}

/// FFmpeg из системы или тот, что указан в переменной BLSCREEN_FFMPEG.
pub fn ffmpeg() -> std::process::Command {
    host_command(std::env::var_os("BLSCREEN_FFMPEG").unwrap_or_else(|| "ffmpeg".into()))
}
