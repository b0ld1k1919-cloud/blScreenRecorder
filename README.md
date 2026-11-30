# blScreenRecorder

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
исходный_код/
  ядро_записи/     запуск FFmpeg, пауза, склейка частей, проверки
  приложение/      окно Tauri, команды, захват Wayland
интерфейс/         страницы, стили, скрипты, шрифты, значки
ресурсы/           значок приложения
готовое_приложение/ сюда собирается AppImage
сборка.sh          сборка AppImage
```

## Запуск готового приложения

Файл лежит в папке [готовое_приложение](готовое_приложение).

```bash
chmod +x готовое_приложение/blScreenRecorder_1.0.0_amd64.AppImage
```

```bash
./готовое_приложение/blScreenRecorder_1.0.0_amd64.AppImage
```

Образ собран на Debian 13, поэтому на более старых дистрибутивах он может не запуститься: тогда соберите из исходников. Если не хватает FUSE, добавьте параметр `--appimage-extract-and-run`. FFmpeg в образ не входит, он берётся из системы.

## Что нужно для работы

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
cargo run --release -p blscreenrecorder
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
cargo test -p blsr-core -- --include-ignored --test-threads=1
```

## Ограничения

- Проверено на Debian 13, XFCE, X11, видеокарта NVIDIA.
- Захват на Wayland написан, но на настоящей сессии Wayland не проверялся.
- На Wayland экран или окно выбираются в системном окне, выделения области нет.
- На Wayland горячие клавиши могут не работать.
- Запись окна берёт прямоугольник, который окно занимает на экране. Если окно перекрыть или передвинуть, в записи будет то, что оказалось в этом месте.
- Окна «Интеграции» и «Настройки» пока пустые.

## Лицензия и благодарности

GNU General Public License v3.0 или новее, см. [LICENSE](LICENSE).

Идея и набор функций вдохновлены [SimpleScreenRecorder](https://github.com/MaartenBaert/ssr), автор Maarten Baert. blScreenRecorder написан с нуля, код SimpleScreenRecorder в нём не используется. Проекты не связаны между собой.
