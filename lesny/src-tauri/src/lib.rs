mod errors;
mod pandoc_handler;
mod template_manager;

use errors::LesnyResult;
use pandoc_handler::{BatchConversionResult, ConversionOptions, PandocHandler};
use template_manager::{Template, TemplateManager, TemplateType};
use tauri::Manager;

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

/// Convert multiple documents in parallel
#[tauri::command]
fn convert_batch(options_list: Vec<ConversionOptions>) -> Vec<BatchConversionResult> {
    PandocHandler::convert_batch(options_list)
}

/// List templates of a specific type
#[tauri::command]
fn list_templates(app: tauri::AppHandle, template_type: TemplateType) -> LesnyResult<Vec<Template>> {
    TemplateManager::list_templates(&app, template_type)
}

/// Save a template
#[tauri::command]
fn save_template(
    app: tauri::AppHandle,
    name: String,
    template_type: TemplateType,
    content: String,
) -> LesnyResult<String> {
    TemplateManager::save_template(&app, name, template_type, content)
}

/// Get template path
#[tauri::command]
fn get_template_path(
    app: tauri::AppHandle,
    name: String,
    template_type: TemplateType,
) -> LesnyResult<String> {
    TemplateManager::get_template_path(&app, name, template_type)
}

/// Delete a template
#[tauri::command]
fn delete_template(
    app: tauri::AppHandle,
    name: String,
    template_type: TemplateType,
) -> LesnyResult<()> {
    TemplateManager::delete_template(&app, name, template_type)
}

/// Read template content
#[tauri::command]
fn read_template(
    app: tauri::AppHandle,
    name: String,
    template_type: TemplateType,
) -> LesnyResult<String> {
    TemplateManager::read_template(&app, name, template_type)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            // Initialize template directories on first run
            if let Err(e) = TemplateManager::initialize_template_dirs(&app.handle()) {
                eprintln!("Failed to initialize template directories: {}", e);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            check_pandoc,
            detect_pandoc_path,
            convert_document,
            convert_batch,
            list_templates,
            save_template,
            get_template_path,
            delete_template,
            read_template
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
