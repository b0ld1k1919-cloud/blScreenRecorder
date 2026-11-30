//! Добавляет AppImage в меню приложений текущего пользователя (раздел «Мультимедиа»).
//! Права администратора не нужны. Если файл переместили, путь обновится при следующем запуске.
use std::path::{Path, PathBuf};
use std::{env, fs, io};

const ICON: &[u8] = include_bytes!("../значки/icon.png");

/// Путь в строке Exec по правилам формата .desktop.
fn quote(path: &str) -> String {
    let mut inner = String::new();
    for c in path.chars() {
        match c {
            '"' | '`' | '$' => {
                inner.push_str("\\\\");
                inner.push(c);
            }
            '\\' => inner.push_str("\\\\\\\\"),
            '%' => inner.push_str("%%"),
            _ => inner.push(c),
        }
    }
    format!("\"{inner}\"")
}

fn entry(appimage: &str, icon: &Path) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=blScreen\nGenericName=Screen Recorder\nGenericName[ru]=Запись экрана\n\
         Comment=Record screen and audio\nComment[ru]=Запись экрана и звука\nExec={}\nIcon={}\nTerminal=false\n\
         Categories=AudioVideo;Video;Recorder;\nKeywords=record;screen;video;запись;экран;\nStartupWMClass=blscreen\n",
        quote(appimage),
        icon.display()
    )
}

fn write_changed(path: &Path, data: &[u8]) -> io::Result<()> {
    if fs::read(path).is_ok_and(|old| old == data) {
        return Ok(());
    }
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, data)
}

fn install_into(data_home: &Path, appimage: &str) -> io::Result<()> {
    // Перевод строки в имени файла испортил бы запись меню.
    if appimage.chars().any(char::is_control) {
        return Ok(());
    }
    let icon = data_home.join("icons/hicolor/512x512/apps/blscreen.png");
    write_changed(&icon, ICON)?;
    write_changed(&data_home.join("applications/blscreen.desktop"), entry(appimage, &icon).as_bytes())
}

/// Срабатывает только при запуске из AppImage.
pub fn register() {
    let Ok(appimage) = env::var("APPIMAGE") else { return };
    let data_home = env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    if let Some(data_home) = data_home {
        if let Err(e) = install_into(&data_home, &appimage) {
            eprintln!("blScreen: меню приложений: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_is_written_into_multimedia() {
        let dir = env::temp_dir().join(format!("blscreen-menu-{}", std::process::id()));
        install_into(&dir, "/home/u/Мои файлы/app 100%.AppImage").unwrap();
        let text = fs::read_to_string(dir.join("applications/blscreen.desktop")).unwrap();
        assert!(text.contains("Exec=\"/home/u/Мои файлы/app 100%%.AppImage\"\n"));
        assert!(text.contains("Categories=AudioVideo;"));
        assert!(dir.join("icons/hicolor/512x512/apps/blscreen.png").is_file());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn broken_name_is_ignored() {
        let dir = env::temp_dir().join(format!("blscreen-menu-bad-{}", std::process::id()));
        install_into(&dir, "/tmp/a\nExec=x").unwrap();
        assert!(!dir.exists());
    }
}
