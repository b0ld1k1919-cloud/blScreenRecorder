//! Недостающие системные программы и их установка.
//! Пароль спрашивает системное окно (pkexec), приложение его не видит.
use blscreen_core::{host_command, Error};

const MANAGERS: [(&str, &[&str]); 4] = [
    ("apt-get", &["install", "-y"]),
    ("dnf", &["install", "-y"]),
    ("pacman", &["-S", "--needed", "--noconfirm"]),
    ("zypper", &["--non-interactive", "install"]),
];

fn in_path(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join(program).is_file()))
}

/// Программы, без которых часть функций не работает.
pub fn missing(wayland: bool) -> Vec<&'static str> {
    let mut needed = vec!["ffmpeg", "pactl"];
    if !wayland {
        needed.push("xwininfo");
    }
    needed.retain(|p| !(in_path(p) || (*p == "ffmpeg" && std::env::var_os("BLSCREEN_FFMPEG").is_some())));
    needed
}

/// Название пакета в конкретном дистрибутиве.
fn package(manager: &str, program: &str) -> Option<&'static str> {
    Some(match (program, manager) {
        ("ffmpeg", "dnf") => "ffmpeg-free",
        ("ffmpeg", _) => "ffmpeg",
        ("pactl", "pacman") => "libpulse",
        ("pactl", _) => "pulseaudio-utils",
        ("xwininfo", "apt-get") => "x11-utils",
        ("xwininfo", "pacman") => "xorg-xwininfo",
        ("xwininfo", _) => "xwininfo",
        _ => return None,
    })
}

fn arguments(manager: &str, programs: &[&str]) -> Option<Vec<&'static str>> {
    let &(name, flags) = MANAGERS.iter().find(|m| m.0 == manager)?;
    let mut args = vec![name];
    args.extend_from_slice(flags);
    args.extend(programs.iter().filter_map(|p| package(manager, p)));
    Some(args)
}

fn plan(programs: &[&str]) -> Option<Vec<&'static str>> {
    let manager = MANAGERS.iter().find(|m| in_path(m.0))?.0;
    arguments(manager, programs)
}

/// Команда, которую можно выполнить и вручную.
pub fn command_line(programs: &[&str]) -> String {
    if programs.is_empty() {
        return String::new();
    }
    plan(programs).map(|args| format!("sudo {}", args.join(" "))).unwrap_or_default()
}

pub fn install(wayland: bool) -> Result<(), Error> {
    let programs = missing(wayland);
    if programs.is_empty() {
        return Ok(());
    }
    let args = plan(&programs).ok_or_else(|| Error::new("no_manager", programs.join(", ")))?;
    let out = host_command("pkexec").args(&args).output().map_err(|e| Error::new("no_pkexec", e))?;
    match out.status.code() {
        Some(0) => Ok(()),
        Some(126 | 127) => Err(Error::new("not_allowed", command_line(&programs))),
        _ => Err(Error::new("install_failed", format!("{}\n{}", command_line(&programs), String::from_utf8_lossy(&out.stderr)))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packages_match_the_distribution() {
        let all = ["ffmpeg", "pactl", "xwininfo"];
        assert_eq!(arguments("apt-get", &all).unwrap().join(" "), "apt-get install -y ffmpeg pulseaudio-utils x11-utils");
        assert_eq!(arguments("pacman", &all).unwrap().join(" "), "pacman -S --needed --noconfirm ffmpeg libpulse xorg-xwininfo");
        assert!(arguments("unknown", &all).is_none());
    }

    #[test]
    fn nothing_missing_means_no_command() {
        assert!(command_line(&[]).is_empty());
    }
}
