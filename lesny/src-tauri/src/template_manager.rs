use crate::errors::{LesnyError, LesnyResult};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

/// Template type categorization
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TemplateType {
    Css,
    Latex,
    Typst,
}

impl TemplateType {
    /// Get file extension for this template type
    pub fn extension(&self) -> &str {
        match self {
            TemplateType::Css => "css",
            TemplateType::Latex => "tex",
            TemplateType::Typst => "typ",
        }
    }

    /// Get subdirectory name for this template type
    pub fn subdir(&self) -> &str {
        match self {
            TemplateType::Css => "css",
            TemplateType::Latex => "latex",
            TemplateType::Typst => "typst",
        }
    }
}

/// Template metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Template {
    pub name: String,
    pub template_type: TemplateType,
    pub path: String,
}

/// Template manager for handling custom templates
pub struct TemplateManager;

impl TemplateManager {
    /// Get the base templates directory path
    pub fn get_templates_dir(app: &AppHandle) -> LesnyResult<PathBuf> {
        let app_data = app
            .path()
            .app_data_dir()
            .map_err(|e| LesnyError::FileSystemError(format!("Failed to get app data dir: {}", e)))?;

        let templates_dir = app_data.join("templates");
        Ok(templates_dir)
    }

    /// Initialize template directories if they don't exist
    pub fn initialize_template_dirs(app: &AppHandle) -> LesnyResult<()> {
        let base_dir = Self::get_templates_dir(app)?;

        // Create base templates directory
        if !base_dir.exists() {
            fs::create_dir_all(&base_dir).map_err(|e| {
                LesnyError::FileSystemError(format!("Failed to create templates directory: {}", e))
            })?;
        }

        // Create subdirectories for each template type
        for template_type in [TemplateType::Css, TemplateType::Latex, TemplateType::Typst] {
            let subdir = base_dir.join(template_type.subdir());
            if !subdir.exists() {
                fs::create_dir_all(&subdir).map_err(|e| {
                    LesnyError::FileSystemError(format!(
                        "Failed to create {} template directory: {}",
                        template_type.subdir(),
                        e
                    ))
                })?;
            }
        }

        Ok(())
    }

    /// List all templates of a specific type
    pub fn list_templates(app: &AppHandle, template_type: TemplateType) -> LesnyResult<Vec<Template>> {
        let templates_dir = Self::get_templates_dir(app)?;
        let type_dir = templates_dir.join(template_type.subdir());

        if !type_dir.exists() {
            return Ok(Vec::new());
        }

        let entries = fs::read_dir(&type_dir).map_err(|e| {
            LesnyError::FileSystemError(format!("Failed to read templates directory: {}", e))
        })?;

        let mut templates = Vec::new();

        for entry in entries {
            let entry = entry.map_err(|e| {
                LesnyError::FileSystemError(format!("Failed to read directory entry: {}", e))
            })?;

            let path = entry.path();
            if path.is_file() {
                if let Some(extension) = path.extension() {
                    if extension == template_type.extension() {
                        if let Some(name) = path.file_name() {
                            templates.push(Template {
                                name: name.to_string_lossy().to_string(),
                                template_type: template_type.clone(),
                                path: path.to_string_lossy().to_string(),
                            });
                        }
                    }
                }
            }
        }

        templates.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(templates)
    }

    /// Save a template file from content
    pub fn save_template(
        app: &AppHandle,
        name: String,
        template_type: TemplateType,
        content: String,
    ) -> LesnyResult<String> {
        let templates_dir = Self::get_templates_dir(app)?;
        let type_dir = templates_dir.join(template_type.subdir());

        // Ensure directory exists
        if !type_dir.exists() {
            fs::create_dir_all(&type_dir).map_err(|e| {
                LesnyError::FileSystemError(format!("Failed to create template directory: {}", e))
            })?;
        }

        // Sanitize filename
        let safe_name = name.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_");
        let file_name = if safe_name.ends_with(&format!(".{}", template_type.extension())) {
            safe_name
        } else {
            format!("{}.{}", safe_name, template_type.extension())
        };

        let file_path = type_dir.join(&file_name);

        // Write content to file
        fs::write(&file_path, content).map_err(|e| {
            LesnyError::FileSystemError(format!("Failed to write template file: {}", e))
        })?;

        Ok(file_path.to_string_lossy().to_string())
    }

    /// Get the full path of a template by name
    pub fn get_template_path(
        app: &AppHandle,
        name: String,
        template_type: TemplateType,
    ) -> LesnyResult<String> {
        let templates_dir = Self::get_templates_dir(app)?;
        let type_dir = templates_dir.join(template_type.subdir());
        let file_path = type_dir.join(&name);

        if !file_path.exists() {
            return Err(LesnyError::FileSystemError(format!(
                "Template not found: {}",
                name
            )));
        }

        Ok(file_path.to_string_lossy().to_string())
    }

    /// Delete a template
    pub fn delete_template(
        app: &AppHandle,
        name: String,
        template_type: TemplateType,
    ) -> LesnyResult<()> {
        let templates_dir = Self::get_templates_dir(app)?;
        let type_dir = templates_dir.join(template_type.subdir());
        let file_path = type_dir.join(&name);

        if !file_path.exists() {
            return Err(LesnyError::FileSystemError(format!(
                "Template not found: {}",
                name
            )));
        }

        fs::remove_file(&file_path).map_err(|e| {
            LesnyError::FileSystemError(format!("Failed to delete template: {}", e))
        })?;

        Ok(())
    }

    /// Read template content
    pub fn read_template(
        app: &AppHandle,
        name: String,
        template_type: TemplateType,
    ) -> LesnyResult<String> {
        let path = Self::get_template_path(app, name, template_type)?;
        fs::read_to_string(Path::new(&path)).map_err(|e| {
            LesnyError::FileSystemError(format!("Failed to read template: {}", e))
        })
    }
}
