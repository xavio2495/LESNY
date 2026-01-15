use crate::errors::{LesnyError, LesnyResult};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Typst handler for converting Markdown to PDF using Typst
pub struct TypstHandler {
    typst_path: PathBuf,
}

/// Options for Typst conversion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypstConversionOptions {
    pub input_path: String,
    pub output_path: Option<String>,
    pub template_path: Option<String>,
}

impl TypstHandler {
    /// Detect Typst installation and return handler
    pub fn new() -> LesnyResult<Self> {
        let typst_path = Self::detect_typst()?;
        Ok(Self { typst_path })
    }

    /// Detect Typst binary on the system
    fn detect_typst() -> LesnyResult<PathBuf> {
        #[cfg(target_os = "windows")]
        let which_cmd = "where";
        #[cfg(not(target_os = "windows"))]
        let which_cmd = "which";

        let output = Command::new(which_cmd)
            .arg("typst")
            .output()
            .map_err(|_| LesnyError::TypstNotFound)?;

        if !output.status.success() {
            return Err(LesnyError::TypstNotFound);
        }

        let path_str = String::from_utf8_lossy(&output.stdout);
        let path = path_str.lines().next().ok_or(LesnyError::TypstNotFound)?;

        Ok(PathBuf::from(path.trim()))
    }

    /// Get Typst version
    pub fn get_version(&self) -> LesnyResult<String> {
        let output = Command::new(&self.typst_path)
            .arg("--version")
            .output()
            .map_err(|e| LesnyError::TypstExecutionFailed(e.to_string()))?;

        if !output.status.success() {
            return Err(LesnyError::TypstExecutionFailed(
                "Failed to get Typst version".to_string(),
            ));
        }

        let version = String::from_utf8_lossy(&output.stdout);
        Ok(version.trim().to_string())
    }

    /// Convert Markdown to PDF using Typst
    pub fn convert(&self, options: TypstConversionOptions) -> LesnyResult<String> {
        let input_path = Path::new(&options.input_path);
        
        if !input_path.exists() {
            return Err(LesnyError::FileSystemError(format!(
                "Input file not found: {}",
                options.input_path
            )));
        }

        // Determine output path
        let output_path = if let Some(ref path) = options.output_path {
            PathBuf::from(path)
        } else {
            input_path.with_extension("pdf")
        };

        let mut cmd = Command::new(&self.typst_path);
        cmd.arg("compile");
        cmd.arg(&options.input_path);
        cmd.arg(&output_path);

        // Add template if provided
        if let Some(template_path) = &options.template_path {
            cmd.arg("--template");
            cmd.arg(template_path);
        }

        let output = cmd
            .output()
            .map_err(|e| LesnyError::TypstExecutionFailed(e.to_string()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(LesnyError::TypstExecutionFailed(format!(
                "Typst conversion failed: {}",
                stderr
            )));
        }

        Ok(format!(
            "Successfully converted to PDF: {}",
            output_path.display()
        ))
    }

    /// Batch convert multiple files in parallel using Rayon
    pub fn convert_batch(
        &self,
        conversions: Vec<TypstConversionOptions>,
    ) -> Vec<BatchTypstResult> {
        use rayon::prelude::*;

        conversions
            .into_par_iter()
            .map(|options| {
                let file_name = Path::new(&options.input_path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknown")
                    .to_string();

                match self.convert(options) {
                    Ok(message) => BatchTypstResult {
                        file: file_name,
                        success: true,
                        message,
                    },
                    Err(e) => BatchTypstResult {
                        file: file_name,
                        success: false,
                        message: e.to_string(),
                    },
                }
            })
            .collect()
    }
}

/// Result of a single batch conversion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchTypstResult {
    pub file: String,
    pub success: bool,
    pub message: String,
}

/// Detect Typst path (standalone function for Tauri command)
pub fn detect_typst_path() -> LesnyResult<String> {
    let path = TypstHandler::detect_typst()?;
    Ok(path.to_string_lossy().to_string())
}
