fn main() {
    // Права окон лежат в папке «права», а не в стандартной «capabilities».
    let attributes = tauri_build::Attributes::new().capabilities_path_pattern("./права/**/*");
    tauri_build::try_build(attributes).expect("ошибка настройки сборки Tauri");
}
