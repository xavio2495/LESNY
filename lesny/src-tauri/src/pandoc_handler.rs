use crate::errors::{LesnyError, LesnyResult};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Command;

/// Supported output formats
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    Html,
    Pdf,
    Docx,
}

impl OutputFormat {
    /// Get the file extension for this format
    #[allow(dead_code)]
    pub fn extension(&self) -> &str {
        match self {
            OutputFormat::Html => "html",
            OutputFormat::Pdf => "pdf",
            OutputFormat::Docx => "docx",
        }
    }

    /// Get the Pandoc format string
    pub fn pandoc_format(&self) -> &str {
        match self {
            OutputFormat::Html => "html",
            OutputFormat::Pdf => "pdf",
            OutputFormat::Docx => "docx",
        }
    }
}

/// Conversion options for Pandoc
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversionOptions {
    pub input_path: String,
    pub output_format: OutputFormat,
    pub output_path: Option<String>,
    pub template_path: Option<String>,
    pub filters: Vec<String>,
    pub enable_toc: bool,
    pub enable_citations: bool,
    pub numbered_sections: bool,
    pub smart_typography: bool,
    pub standalone: bool,
    pub bibliography_path: Option<String>,
    pub csl_path: Option<String>,
    pub metadata_title: Option<String>,
    pub metadata_author: Option<String>,
}

impl ConversionOptions {
    /// Validate the conversion options
    pub fn validate(&self) -> LesnyResult<()> {
        let input = PathBuf::from(&self.input_path);
        if !input.exists() {
            return Err(LesnyError::FileSystemError(format!(
                "Input file not found: {}",
                self.input_path
            )));
        }

        if let Some(template) = &self.template_path {
            let template_path = PathBuf::from(template);
            if !template_path.exists() {
                return Err(LesnyError::FileSystemError(format!(
                    "Template file not found: {}",
                    template
                )));
            }
        }

        Ok(())
    }

    /// Build Pandoc command arguments from options
    pub fn build_pandoc_args(&self) -> Vec<String> {
        let mut args = vec![
            self.input_path.clone(),
            "-f".to_string(),
            "markdown".to_string(),
            "-t".to_string(),
            self.output_format.pandoc_format().to_string(),
        ];

        // Set output file
        if let Some(output) = &self.output_path {
            args.push("-o".to_string());
            args.push(output.clone());
        }

        // Table of contents
        if self.enable_toc {
            args.push("--toc".to_string());
        }

        // Citations
        if self.enable_citations {
            args.push("--citeproc".to_string());
        }

        // Numbered sections
        if self.numbered_sections {
            args.push("-N".to_string());
        }

        // Smart typography
        if self.smart_typography {
            args.push("--smart".to_string());
        }

        // Standalone mode
        if self.standalone {
            args.push("-s".to_string());
        }

        // Bibliography
        if let Some(bib) = &self.bibliography_path {
            args.push("--bibliography".to_string());
            args.push(bib.clone());
        }

        // CSL style
        if let Some(csl) = &self.csl_path {
            args.push("--csl".to_string());
            args.push(csl.clone());
        }

        // Metadata: title
        if let Some(title) = &self.metadata_title {
            args.push("-M".to_string());
            args.push(format!("title={}", title));
        }

        // Metadata: author
        if let Some(author) = &self.metadata_author {
            args.push("-M".to_string());
            args.push(format!("author={}", author));
        }

        // Template
        if let Some(template) = &self.template_path {
            args.push("--template".to_string());
            args.push(template.clone());
        }

        // Filters
        for filter in &self.filters {
            args.push("--filter".to_string());
            args.push(filter.clone());
        }

        // Set resource path to input directory for images
        if let Some(parent) = PathBuf::from(&self.input_path).parent() {
            args.push("--resource-path".to_string());
            args.push(parent.to_string_lossy().to_string());
        }

        args
    }

    /// Get a preview of the Pandoc command that will be executed
    pub fn preview_command(&self, pandoc_path: &str) -> String {
        let args = self.build_pandoc_args();
        format!("{} {}", pandoc_path, args.join(" "))
    }
}

/// Pandoc handler for detection and execution
pub struct PandocHandler;

impl PandocHandler {
    /// Detect Pandoc binary on the system
    pub fn detect_pandoc() -> LesnyResult<String> {
        // Try 'pandoc --version' to check if pandoc is in PATH
        let output = if cfg!(target_os = "windows") {
            Command::new("where").arg("pandoc").output()
        } else {
            Command::new("which").arg("pandoc").output()
        };

        match output {
            Ok(result) if result.status.success() => {
                let path = String::from_utf8_lossy(&result.stdout).trim().to_string();
                Ok(path)
            }
            _ => Err(LesnyError::PandocNotFound),
        }
    }

    /// Get Pandoc version
    pub fn get_pandoc_version() -> LesnyResult<String> {
        let output = Command::new("pandoc")
            .arg("--version")
            .output()
            .map_err(|_| LesnyError::PandocNotFound)?;

        if !output.status.success() {
            return Err(LesnyError::PandocExecutionFailed(
                "Failed to get Pandoc version".to_string(),
            ));
        }

        let version_output = String::from_utf8_lossy(&output.stdout);
        let version_line = version_output
            .lines()
            .next()
            .ok_or_else(|| LesnyError::InvalidPandocVersion("No version output".to_string()))?;

        Ok(version_line.to_string())
    }

    /// Execute Pandoc conversion
    pub fn convert(options: &ConversionOptions) -> LesnyResult<String> {
        // Validate options first
        options.validate()?;

        let args = options.build_pandoc_args();
        
        let output = Command::new("pandoc")
            .args(&args)
            .output()
            .map_err(|e| LesnyError::PandocExecutionFailed(e.to_string()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(LesnyError::PandocExecutionFailed(stderr.to_string()));
        }

        // If no output path specified, return stdout
        if options.output_path.is_none() {
            return Ok(String::from_utf8_lossy(&output.stdout).to_string());
        }

        Ok(format!(
            "Conversion successful: {}",
            options.output_path.as_ref().unwrap()
        ))
    }

    /// Convert multiple documents in parallel using Rayon
    pub fn convert_batch(options_list: Vec<ConversionOptions>) -> Vec<BatchConversionResult> {
        options_list
            .par_iter()
            .map(|options| {
                let result = Self::convert(options);
                BatchConversionResult {
                    input_path: options.input_path.clone(),
                    success: result.is_ok(),
                    message: match result {
                        Ok(msg) => msg,
                        Err(e) => e.to_string(),
                    },
                }
            })
            .collect()
    }
}

/// Result of a single conversion in a batch
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchConversionResult {
    pub input_path: String,
    pub success: bool,
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_format_extension() {
        assert_eq!(OutputFormat::Html.extension(), "html");
        assert_eq!(OutputFormat::Pdf.extension(), "pdf");
        assert_eq!(OutputFormat::Docx.extension(), "docx");
    }

    #[test]
    fn test_pandoc_args_basic() {
        let options = ConversionOptions {
            input_path: "test.md".to_string(),
            output_format: OutputFormat::Html,
            output_path: Some("output.html".to_string()),
            template_path: None,
            filters: vec![],
            enable_toc: false,
            enable_citations: false,
            numbered_sections: false,
        };

        let args = options.build_pandoc_args();
        assert!(args.contains(&"test.md".to_string()));
        assert!(args.contains(&"-o".to_string()));
        assert!(args.contains(&"output.html".to_string()));
    }

    #[test]
    fn test_pandoc_args_with_toc() {
        let options = ConversionOptions {
            input_path: "test.md".to_string(),
            output_format: OutputFormat::Html,
            output_path: None,
            template_path: None,
            filters: vec![],
            enable_toc: true,
            enable_citations: false,
            numbered_sections: false,
        };

        let args = options.build_pandoc_args();
        assert!(args.contains(&"--toc".to_string()));
    }
}
