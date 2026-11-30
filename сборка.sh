#!/usr/bin/env bash
# Собирает AppImage и кладёт его в папку «готовое-приложение».
# Нужен tauri-cli: cargo install tauri-cli --version '^2' --locked
set -euo pipefail
cd "$(dirname "$0")"
(cd исходный-код/приложение && APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build)
mkdir -p готовое-приложение
cp target/release/bundle/appimage/blScreen_*.AppImage target/release/bundle/deb/blScreen_*.deb target/release/bundle/rpm/blScreen-*.rpm готовое-приложение/
