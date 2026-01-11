mod errors;
mod pandoc_handler;

use errors::LesnyResult;
use pandoc_handler::{ConversionOptions, PandocHandler};

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

/// Check if Pandoc is installed and get version info
#[tauri::command]
fn check_pandoc() -> LesnyResult<String> {
    PandocHandler::get_pandoc_version()
}

/// Detect Pandoc binary location
#[tauri::command]
fn detect_pandoc_path() -> LesnyResult<String> {
    PandocHandler::detect_pandoc()
}

/// Convert a document using Pandoc
#[tauri::command]
fn convert_document(options: ConversionOptions) -> LesnyResult<String> {
    PandocHandler::convert(&options)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            check_pandoc,
            detect_pandoc_path,
            convert_document
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
