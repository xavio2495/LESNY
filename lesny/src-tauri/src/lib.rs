mod errors;
mod pandoc_handler;
mod template_manager;
mod typst_handler;

use errors::LesnyResult;
use pandoc_handler::{BatchConversionResult, ConversionOptions, PandocHandler};
use template_manager::{Template, TemplateManager, TemplateType};
use typst_handler::{BatchTypstResult, TypstConversionOptions, TypstHandler};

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

/// Get command preview
#[tauri::command]
fn preview_pandoc_command(options: ConversionOptions) -> LesnyResult<String> {
    let pandoc_path = PandocHandler::detect_pandoc()?;
    Ok(options.preview_command(&pandoc_path))
}

/// Generate HTML preview for a file without saving
#[tauri::command]
fn generate_preview(options: ConversionOptions) -> LesnyResult<String> {
    PandocHandler::generate_preview(&options)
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

// Typst Commands

#[tauri::command]
fn check_typst() -> Result<String, String> {
    match TypstHandler::new() {
        Ok(handler) => handler.get_version().map_err(|e| e.to_string()),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
fn detect_typst_path() -> Result<String, String> {
    typst_handler::detect_typst_path().map_err(|e| e.to_string())
}

#[tauri::command]
fn convert_with_typst(options: TypstConversionOptions) -> Result<String, String> {
    let handler = TypstHandler::new().map_err(|e| e.to_string())?;
    handler.convert(options).map_err(|e| e.to_string())
}

#[tauri::command]
fn convert_batch_typst(conversions: Vec<TypstConversionOptions>) -> Vec<BatchTypstResult> {
    match TypstHandler::new() {
        Ok(handler) => handler.convert_batch(conversions),
        Err(e) => conversions
            .iter()
            .map(|opts| BatchTypstResult {
                file: opts.input_path.clone(),
                success: false,
                message: e.to_string(),
            })
            .collect(),
    }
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
            preview_pandoc_command,
            generate_preview,
            list_templates,
            save_template,
            get_template_path,
            delete_template,
            read_template,
            check_typst,
            detect_typst_path,
            convert_with_typst,
            convert_batch_typst
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
