# blScreen

<img src="ресурсы/значок.png" width="128" alt="Значок blScreen">

Запись экрана и звука в Linux. Интерфейс на HTML, CSS и JavaScript, программная часть на Rust, кодирование выполняет FFmpeg.

## Возможности

- Запись всего экрана, выделенной области или окна.
- Звук системы и микрофон, по отдельности или вместе.
- Пауза и продолжение, сохранение или удаление записи.
- Контейнеры MP4, MKV, WebM, MOV.
- Видеокодеки H.264, H.265, VP9, AV1, а также H.264 на видеокарте (VAAPI, NVENC).
- Аудиокодеки AAC, Opus, Vorbis, MP3, FLAC.
- Свои профили и готовые профили (YouTube, игры, уроки, маленький файл, монтаж, веб).
- Горячие клавиши: `Ctrl+Alt+R` старт и пауза, `Ctrl+Alt+S` сохранить.
- Русский и английский язык.

## Стек технологий

| Часть | Технология |
|---|---|
| Окно | Tauri 2, WebKitGTK 4.1 |
| Интерфейс | HTML, CSS, JavaScript без фреймворков |
| Программная часть | Rust |
| Кодирование | FFmpeg (отдельный процесс) |
| Захват на X11 | FFmpeg `x11grab` |
| Захват на Wayland | XDG Desktop Portal (`ashpd`) и PipeWire |
| Звук | PulseAudio или PipeWire-Pulse |
| Горячие клавиши и выбор папки | плагины Tauri `global-shortcut` и `dialog` |
| Шрифты | Manrope, Inter, Onest (SIL OFL 1.1) |
| Значки | Lucide (ISC) |

## Скачать и установить

Найдите свою систему, скопируйте одну строку в терминал и введите пароль. Приложение, нужные программы и библиотеки скачаются сами.

### Debian 13+, Ubuntu 24.04+, Linux Mint 22+, Pop!_OS 24.04+, Zorin OS 18+, elementary OS 8+, Kali, MX Linux 25+

```bash
sudo apt update && sudo apt install -y curl && cd /tmp && curl -fLO "https://github.com/b0ld1k1919-cloud/blScreenRecorder/raw/main/%D0%B3%D0%BE%D1%82%D0%BE%D0%B2%D0%BE%D0%B5-%D0%BF%D1%80%D0%B8%D0%BB%D0%BE%D0%B6%D0%B5%D0%BD%D0%B8%D0%B5/blScreen_1.0.0_amd64.deb" && sudo apt install -y ./blScreen_1.0.0_amd64.deb
```

### Fedora 40+, Nobara, Ultramarine

```bash
sudo dnf install -y webkit2gtk4.1 gtk3 pipewire-libs ffmpeg-free pulseaudio-utils xwininfo "https://github.com/b0ld1k1919-cloud/blScreenRecorder/raw/main/%D0%B3%D0%BE%D1%82%D0%BE%D0%B2%D0%BE%D0%B5-%D0%BF%D1%80%D0%B8%D0%BB%D0%BE%D0%B6%D0%B5%D0%BD%D0%B8%D0%B5/blScreen-1.0.0-1.x86_64.rpm"
```

### openSUSE Tumbleweed, Leap 16

```bash
sudo zypper install -y curl ffmpeg pulseaudio-utils xwininfo libwebkit2gtk-4_1-0 libpipewire-0_3-0 && cd /tmp && curl -fLO "https://github.com/b0ld1k1919-cloud/blScreenRecorder/raw/main/%D0%B3%D0%BE%D1%82%D0%BE%D0%B2%D0%BE%D0%B5-%D0%BF%D1%80%D0%B8%D0%BB%D0%BE%D0%B6%D0%B5%D0%BD%D0%B8%D0%B5/blScreen-1.0.0-1.x86_64.rpm" && sudo zypper install -y --allow-unsigned-rpm ./blScreen-1.0.0-1.x86_64.rpm
```

### Arch Linux, Manjaro, EndeavourOS, CachyOS, Garuda

```bash
sudo pacman -Syu --needed --noconfirm curl ffmpeg libpulse libpipewire xorg-xwininfo fuse2 && mkdir -p ~/Applications && cd ~/Applications && curl -fLO "https://github.com/b0ld1k1919-cloud/blScreenRecorder/raw/main/%D0%B3%D0%BE%D1%82%D0%BE%D0%B2%D0%BE%D0%B5-%D0%BF%D1%80%D0%B8%D0%BB%D0%BE%D0%B6%D0%B5%D0%BD%D0%B8%D0%B5/blScreen_1.0.0_amd64.AppImage" && chmod +x blScreen_1.0.0_amd64.AppImage && ./blScreen_1.0.0_amd64.AppImage
```

### RHEL 10, AlmaLinux 10, Rocky Linux 10

```bash
sudo dnf install -y epel-release && sudo dnf install -y curl ffmpeg-free pulseaudio-utils xwininfo fuse-libs && mkdir -p ~/Applications && cd ~/Applications && curl -fLO "https://github.com/b0ld1k1919-cloud/blScreenRecorder/raw/main/%D0%B3%D0%BE%D1%82%D0%BE%D0%B2%D0%BE%D0%B5-%D0%BF%D1%80%D0%B8%D0%BB%D0%BE%D0%B6%D0%B5%D0%BD%D0%B8%D0%B5/blScreen_1.0.0_amd64.AppImage" && chmod +x blScreen_1.0.0_amd64.AppImage && ./blScreen_1.0.0_amd64.AppImage
```

### Void Linux (glibc)

```bash
sudo xbps-install -Sy curl ffmpeg pulseaudio-utils xwininfo fuse && mkdir -p ~/Applications && cd ~/Applications && curl -fLO "https://github.com/b0ld1k1919-cloud/blScreenRecorder/raw/main/%D0%B3%D0%BE%D1%82%D0%BE%D0%B2%D0%BE%D0%B5-%D0%BF%D1%80%D0%B8%D0%BB%D0%BE%D0%B6%D0%B5%D0%BD%D0%B8%D0%B5/blScreen_1.0.0_amd64.AppImage" && chmod +x blScreen_1.0.0_amd64.AppImage && ./blScreen_1.0.0_amd64.AppImage
```

### Gentoo

```bash
sudo emerge --noreplace net-misc/curl media-video/ffmpeg media-libs/libpulse x11-apps/xwininfo sys-fs/fuse:0 && mkdir -p ~/Applications && cd ~/Applications && curl -fLO "https://github.com/b0ld1k1919-cloud/blScreenRecorder/raw/main/%D0%B3%D0%BE%D1%82%D0%BE%D0%B2%D0%BE%D0%B5-%D0%BF%D1%80%D0%B8%D0%BB%D0%BE%D0%B6%D0%B5%D0%BD%D0%B8%D0%B5/blScreen_1.0.0_amd64.AppImage" && chmod +x blScreen_1.0.0_amd64.AppImage && ./blScreen_1.0.0_amd64.AppImage
```

### Solus

```bash
sudo eopkg install -y curl ffmpeg pulseaudio-utils xwininfo && mkdir -p ~/Applications && cd ~/Applications && curl -fLO "https://github.com/b0ld1k1919-cloud/blScreenRecorder/raw/main/%D0%B3%D0%BE%D1%82%D0%BE%D0%B2%D0%BE%D0%B5-%D0%BF%D1%80%D0%B8%D0%BB%D0%BE%D0%B6%D0%B5%D0%BD%D0%B8%D0%B5/blScreen_1.0.0_amd64.AppImage" && chmod +x blScreen_1.0.0_amd64.AppImage && ./blScreen_1.0.0_amd64.AppImage
```

### NixOS

```bash
nix-shell -p curl appimage-run ffmpeg pulseaudio xorg.xwininfo --run 'mkdir -p ~/Applications && cd ~/Applications && curl -fLO "https://github.com/b0ld1k1919-cloud/blScreenRecorder/raw/main/%D0%B3%D0%BE%D1%82%D0%BE%D0%B2%D0%BE%D0%B5-%D0%BF%D1%80%D0%B8%D0%BB%D0%BE%D0%B6%D0%B5%D0%BD%D0%B8%D0%B5/blScreen_1.0.0_amd64.AppImage" && appimage-run blScreen_1.0.0_amd64.AppImage'
```

### Bazzite, Silverblue и другие системы без обычной установки пакетов

В системе уже должен быть FFmpeg.

```bash
mkdir -p ~/Applications && cd ~/Applications && curl -fLO "https://github.com/b0ld1k1919-cloud/blScreenRecorder/raw/main/%D0%B3%D0%BE%D1%82%D0%BE%D0%B2%D0%BE%D0%B5-%D0%BF%D1%80%D0%B8%D0%BB%D0%BE%D0%B6%D0%B5%D0%BD%D0%B8%D0%B5/blScreen_1.0.0_amd64.AppImage" && chmod +x blScreen_1.0.0_amd64.AppImage && ./blScreen_1.0.0_amd64.AppImage
```

**Не подходят:** Debian 12, Ubuntu 22.04, Linux Mint 21 и старше (старая `glibc`), Alpine и другие системы на `musl`, компьютеры не на x86_64.

- Установка проверялась не на всех системах: само приложение проверено только на Debian 13. Если команда выдала ошибку, напишите в [Issues](https://github.com/b0ld1k1919-cloud/blScreenRecorder/issues).
- Приложение появляется в меню, раздел «Мультимедиа».
- Если AppImage пишет про FUSE, добавьте параметр `--appimage-extract-and-run`.
- В Fedora и RHEL пакет `ffmpeg-free` не умеет H.264 через `libx264`: подключите RPM Fusion или выберите WebM с VP9.
- Файлы можно скачать и вручную из папки [готовое-приложение](готовое-приложение).

Удалить в Debian и Ubuntu: `sudo apt remove bl-screen`. AppImage удаляется вместе с файлом `~/.local/share/applications/blscreen.desktop`.

## Ограничения

- Проверено на Debian 13, XFCE, X11, видеокарта NVIDIA.
- Захват на Wayland написан, но на настоящей сессии Wayland не проверялся.
- На Wayland экран или окно выбираются в системном окне, выделения области нет.
- На Wayland горячие клавиши могут не работать.
- Запись окна берёт прямоугольник, который окно занимает на экране. Если окно перекрыть или передвинуть, в записи будет то, что оказалось в этом месте.
- Окна «Интеграции» и «Настройки» пока пустые.
- Видеокарты без NVENC (например GeForce GT 1030) кодируют видео процессором. Для игр на слабом компьютере берите профиль «Игры» и 30 кадров.

## In English

blScreen is a free screen and audio recorder for Linux (X11, Wayland), written in Rust with Tauri and FFmpeg. Download the `.deb`, `.rpm` or `.AppImage` from the [готовое-приложение](готовое-приложение) folder. The interface is available in English and Russian. License: GPL v3.

## Лицензия и благодарности

GNU General Public License v3.0 или новее, см. [LICENSE](LICENSE).

Идея и набор функций вдохновлены [SimpleScreenRecorder](https://github.com/MaartenBaert/ssr), автор Maarten Baert. blScreen написан с нуля, код SimpleScreenRecorder в нём не используется. Проекты не связаны между собой.
