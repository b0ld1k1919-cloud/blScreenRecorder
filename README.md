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

## Структура

```
исходный-код/
  ядро-записи/     запуск FFmpeg, пауза, склейка частей, проверки
  приложение/      окно Tauri, команды, захват Wayland
интерфейс/         страницы, стили, скрипты, шрифты, значки
ресурсы/           исходный значок приложения
готовое-приложение/ сюда собирается AppImage
сборка.sh          сборка AppImage
```

## Скачать и установить

Скопируйте одну строку для своей системы в терминал и введите пароль. Приложение, нужные программы и библиотеки скачаются и установятся сами.

### Debian / Ubuntu / Mint / Pop!_OS

```bash
sudo apt update && sudo apt install -y curl && cd /tmp && curl -fLO "https://github.com/b0ld1k1919-cloud/blScreenRecorder/raw/main/%D0%B3%D0%BE%D1%82%D0%BE%D0%B2%D0%BE%D0%B5-%D0%BF%D1%80%D0%B8%D0%BB%D0%BE%D0%B6%D0%B5%D0%BD%D0%B8%D0%B5/blScreen_1.0.0_amd64.deb" && sudo apt install -y ./blScreen_1.0.0_amd64.deb
```

### Fedora

```bash
sudo dnf install -y webkit2gtk4.1 gtk3 pipewire-libs ffmpeg-free pulseaudio-utils xwininfo "https://github.com/b0ld1k1919-cloud/blScreenRecorder/raw/main/%D0%B3%D0%BE%D1%82%D0%BE%D0%B2%D0%BE%D0%B5-%D0%BF%D1%80%D0%B8%D0%BB%D0%BE%D0%B6%D0%B5%D0%BD%D0%B8%D0%B5/blScreen-1.0.0-1.x86_64.rpm"
```

### openSUSE

```bash
sudo zypper install -y curl ffmpeg pulseaudio-utils xwininfo libwebkit2gtk-4_1-0 libpipewire-0_3-0 && cd /tmp && curl -fLO "https://github.com/b0ld1k1919-cloud/blScreenRecorder/raw/main/%D0%B3%D0%BE%D1%82%D0%BE%D0%B2%D0%BE%D0%B5-%D0%BF%D1%80%D0%B8%D0%BB%D0%BE%D0%B6%D0%B5%D0%BD%D0%B8%D0%B5/blScreen-1.0.0-1.x86_64.rpm" && sudo zypper install -y --allow-unsigned-rpm ./blScreen-1.0.0-1.x86_64.rpm
```

### Arch / Manjaro / EndeavourOS

```bash
sudo pacman -Syu --needed --noconfirm curl ffmpeg libpulse libpipewire xorg-xwininfo fuse2 && mkdir -p ~/Applications && cd ~/Applications && curl -fLO "https://github.com/b0ld1k1919-cloud/blScreenRecorder/raw/main/%D0%B3%D0%BE%D1%82%D0%BE%D0%B2%D0%BE%D0%B5-%D0%BF%D1%80%D0%B8%D0%BB%D0%BE%D0%B6%D0%B5%D0%BD%D0%B8%D0%B5/blScreen_1.0.0_amd64.AppImage" && chmod +x blScreen_1.0.0_amd64.AppImage && ./blScreen_1.0.0_amd64.AppImage
```

### Другие дистрибутивы (AppImage)

```bash
mkdir -p ~/Applications && cd ~/Applications && curl -fLO "https://github.com/b0ld1k1919-cloud/blScreenRecorder/raw/main/%D0%B3%D0%BE%D1%82%D0%BE%D0%B2%D0%BE%D0%B5-%D0%BF%D1%80%D0%B8%D0%BB%D0%BE%D0%B6%D0%B5%D0%BD%D0%B8%D0%B5/blScreen_1.0.0_amd64.AppImage" && chmod +x blScreen_1.0.0_amd64.AppImage && ./blScreen_1.0.0_amd64.AppImage
```

Файлы можно взять и вручную из папки [готовое-приложение](готовое-приложение).

- Нужен 64-битный компьютер (x86_64) и свежая система: пакеты собраны на Debian 13, на старых (например Ubuntu 22.04) они не запустятся.
- Команды для установки проверены не на всех системах: сама сборка проверялась только на Debian 13.
- Пакет `.rpm` не подписан, поэтому в openSUSE команда разрешает установку этого неподписанного файла.
- Для других дистрибутивов поставьте `ffmpeg`, `pactl` и `xwininfo` своим менеджером пакетов. При запуске приложение само предложит это сделать, если знает ваш менеджер.
- Если AppImage пишет про FUSE, добавьте параметр `--appimage-extract-and-run`.
- В Fedora `ffmpeg-free` не содержит кодировщик H.264 (`libx264`): подключите RPM Fusion или выберите WebM с VP9.
- Приложение появляется в меню, раздел «Мультимедиа».
- Язык интерфейса при первом запуске берётся из системы, переключается в шапке.

## In English

blScreen is a free screen and audio recorder for Linux (X11, Wayland), written in Rust with Tauri and FFmpeg. Download the `.deb`, `.rpm` or `.AppImage` from the [готовое-приложение](готовое-приложение) folder. The interface is available in English and Russian. License: GPL v3.

## Что нужно для работы

При запуске приложение само проверяет, каких программ не хватает, и предлагает установить их кнопкой. Пароль спрашивает системное окно `pkexec`, приложение его не видит. Поддерживаются apt, dnf, pacman и zypper; проверка на настоящей установке не проводилась.

- FFmpeg с поддержкой `x11grab` и `pulse`.
- `pactl` для списка звуковых устройств (пакет `pulseaudio-utils`).
- `xwininfo` для выбора окна на X11 (пакет `x11-utils`).
- На Wayland: PipeWire и `xdg-desktop-portal` для вашей рабочей среды.

## Сборка из исходников

Debian 13 и похожие системы:

```bash
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libpipewire-0.3-dev libayatana-appindicator3-dev librsvg2-dev libclang-dev patchelf ffmpeg pulseaudio-utils x11-utils
```

Нужен Rust (https://rustup.rs). Запуск:

```bash
cargo run --release -p blscreen
```

Сборка AppImage:

```bash
cargo install tauri-cli --version '^2' --locked
```

```bash
./сборка.sh
```

Проверки:

```bash
cargo test
```

Проверка настоящей записи экрана (нужна сессия X11):

```bash
cargo test -p blscreen-core -- --include-ignored --test-threads=1
```

## Ограничения

- Проверено на Debian 13, XFCE, X11, видеокарта NVIDIA.
- Захват на Wayland написан, но на настоящей сессии Wayland не проверялся.
- На Wayland экран или окно выбираются в системном окне, выделения области нет.
- На Wayland горячие клавиши могут не работать.
- Запись окна берёт прямоугольник, который окно занимает на экране. Если окно перекрыть или передвинуть, в записи будет то, что оказалось в этом месте.
- Окна «Интеграции» и «Настройки» пока пустые.
- Видеокарты без NVENC (например GeForce GT 1030) кодируют видео процессором. Для игр на слабом компьютере берите профиль «Игры» и 30 кадров.

## Лицензия и благодарности

GNU General Public License v3.0 или новее, см. [LICENSE](LICENSE).

Идея и набор функций вдохновлены [SimpleScreenRecorder](https://github.com/MaartenBaert/ssr), автор Maarten Baert. blScreen написан с нуля, код SimpleScreenRecorder в нём не используется. Проекты не связаны между собой.
