#!/usr/bin/env bash
# Собирает AppImage и кладёт его в папку «готовое_приложение».
# Нужен tauri-cli: cargo install tauri-cli --version '^2' --locked
set -euo pipefail
cd "$(dirname "$0")"
(cd исходный_код/приложение && APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build)
mkdir -p готовое_приложение
cp target/release/bundle/appimage/*.AppImage готовое_приложение/
