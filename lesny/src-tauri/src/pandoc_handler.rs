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
    Latex,
    Markdown,
    #[serde(rename = "gfm")]
    Gfm,
    #[serde(rename = "commonmark")]
    CommonMark,
    Rtf,
    Odt,
    Epub,
    #[serde(rename = "epub3")]
    Epub3,
    Asciidoc,
    Rst,
    Org,
    Mediawiki,
    Textile,
    Plain,
    Pptx,
    Beamer,
    #[serde(rename = "revealjs")]
    RevealJs,
    #[serde(rename = "dzslides")]
    DzSlides,
    Context,
    Man,
}

impl OutputFormat {
    /// Get the file extension for this format
    #[allow(dead_code)]
    pub fn extension(&self) -> &str {
        match self {
            OutputFormat::Html => "html",
            OutputFormat::Pdf => "pdf",
            OutputFormat::Docx => "docx",
            OutputFormat::Latex => "tex",
            OutputFormat::Markdown => "md",
            OutputFormat::Gfm => "md",
            OutputFormat::CommonMark => "md",
            OutputFormat::Rtf => "rtf",
            OutputFormat::Odt => "odt",
            OutputFormat::Epub => "epub",
            OutputFormat::Epub3 => "epub",
            OutputFormat::Asciidoc => "asciidoc",
            OutputFormat::Rst => "rst",
            OutputFormat::Org => "org",
            OutputFormat::Mediawiki => "mediawiki",
            OutputFormat::Textile => "textile",
            OutputFormat::Plain => "txt",
            OutputFormat::Pptx => "pptx",
            OutputFormat::Beamer => "tex",
            OutputFormat::RevealJs => "html",
            OutputFormat::DzSlides => "html",
            OutputFormat::Context => "tex",
            OutputFormat::Man => "1",
        }
    }

    /// Get the Pandoc format string
    pub fn pandoc_format(&self) -> &str {
        match self {
            OutputFormat::Html => "html",
            OutputFormat::Pdf => "pdf",
            OutputFormat::Docx => "docx",
            OutputFormat::Latex => "latex",
            OutputFormat::Markdown => "markdown",
            OutputFormat::Gfm => "gfm",
            OutputFormat::CommonMark => "commonmark",
            OutputFormat::Rtf => "rtf",
            OutputFormat::Odt => "odt",
            OutputFormat::Epub => "epub",
            OutputFormat::Epub3 => "epub3",
            OutputFormat::Asciidoc => "asciidoc",
            OutputFormat::Rst => "rst",
            OutputFormat::Org => "org",
            OutputFormat::Mediawiki => "mediawiki",
            OutputFormat::Textile => "textile",
            OutputFormat::Plain => "plain",
            OutputFormat::Pptx => "pptx",
            OutputFormat::Beamer => "beamer",
            OutputFormat::RevealJs => "revealjs",
            OutputFormat::DzSlides => "dzslides",
            OutputFormat::Context => "context",
            OutputFormat::Man => "man",
        }
    }

    /// Get a human-readable label for the format
    #[allow(dead_code)]
    pub fn label(&self) -> &str {
        match self {
            OutputFormat::Html => "HTML",
            OutputFormat::Pdf => "PDF",
            OutputFormat::Docx => "Word (DOCX)",
            OutputFormat::Latex => "LaTeX",
            OutputFormat::Markdown => "Markdown",
            OutputFormat::Gfm => "GitHub Flavored Markdown",
            OutputFormat::CommonMark => "CommonMark",
            OutputFormat::Rtf => "Rich Text Format (RTF)",
            OutputFormat::Odt => "OpenDocument (ODT)",
            OutputFormat::Epub => "EPUB (eBook)",
            OutputFormat::Epub3 => "EPUB3 (eBook)",
            OutputFormat::Asciidoc => "AsciiDoc",
            OutputFormat::Rst => "reStructuredText",
            OutputFormat::Org => "Org-mode",
            OutputFormat::Mediawiki => "MediaWiki",
            OutputFormat::Textile => "Textile",
            OutputFormat::Plain => "Plain Text",
            OutputFormat::Pptx => "PowerPoint (PPTX)",
            OutputFormat::Beamer => "Beamer (PDF Slides)",
            OutputFormat::RevealJs => "Reveal.js (HTML Slides)",
            OutputFormat::DzSlides => "DZSlides (HTML Slides)",
            OutputFormat::Context => "ConTeXt",
            OutputFormat::Man => "Man Page",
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
        ];

        // Add smart typography extension to input format if enabled
        let input_format = if self.smart_typography {
            "markdown+smart".to_string()
        } else {
            "markdown".to_string()
        };
        args.push(input_format);

        args.push("-t".to_string());
        args.push(self.output_format.pandoc_format().to_string());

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

    /// Detect Pandoc input format from file extension
    fn detect_input_format(path: &PathBuf) -> LesnyResult<String> {
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|s| s.to_lowercase())
            .ok_or_else(|| LesnyError::FileSystemError(
                "Unable to determine file extension".to_string()
            ))?;

        let format = match extension.as_str() {
            // Markdown variants
            "md" | "markdown" | "mdown" | "mkd" | "mkdn" => "markdown",
            
            // HTML
            "html" | "htm" => "html",
            
            // LaTeX
            "tex" | "latex" => "latex",
            
            // Word/Office
            "docx" => "docx",
            "odt" => "odt",
            
            // eBooks
            "epub" => "epub",
            
            // Markup languages
            "rst" | "rest" => "rst",
            "org" => "org",
            "textile" => "textile",
            "mediawiki" | "wiki" => "mediawiki",
            "asciidoc" | "adoc" | "asc" => "asciidoc",
            "rtf" => "rtf",
            
            // Documentation
            "docbook" | "dbk" => "docbook",
            "opml" => "opml",
            "man" => "man",
            
            // Other
            "fb2" => "fb2",
            "ipynb" => "ipynb",
            "t2t" => "t2t",
            "csv" => "csv",
            "tsv" => "tsv",
            
            _ => return Err(LesnyError::FileSystemError(
                format!("Unsupported file format: .{}", extension)
            )),
        };

        Ok(format.to_string())
    }

    /// Generate HTML preview for a file without saving to disk
    /// Always converts to HTML for universal preview rendering
    pub fn generate_preview(options: &ConversionOptions) -> LesnyResult<String> {
        // Validate input file exists
        let input = PathBuf::from(&options.input_path);
        if !input.exists() {
            return Err(LesnyError::FileSystemError(format!(
                "Input file not found: {}",
                options.input_path
            )));
        }

        // Detect input format from file extension
        let input_format = Self::detect_input_format(&input)?;

        // Build args for HTML conversion (always standalone for preview)
        let mut args = vec![
            options.input_path.clone(),
            "-f".to_string(),
        ];

        // Add smart typography extension for markdown formats if enabled
        let format_with_extensions = if options.smart_typography && 
            (input_format.starts_with("markdown") || input_format == "gfm" || input_format == "commonmark") {
            format!("{}+smart", input_format)
        } else {
            input_format
        };
        args.push(format_with_extensions);

        args.push("-t".to_string());
        args.push("html".to_string());

        // Always standalone for preview (includes CSS and proper HTML structure)
        args.push("-s".to_string());

        // Apply same options as conversion (for accurate preview)
        if options.enable_toc {
            args.push("--toc".to_string());
        }

        if options.enable_citations {
            args.push("--citeproc".to_string());
        }

        if options.numbered_sections {
            args.push("-N".to_string());
        }

        if let Some(bib) = &options.bibliography_path {
            args.push("--bibliography".to_string());
            args.push(bib.clone());
        }

        if let Some(csl) = &options.csl_path {
            args.push("--csl".to_string());
            args.push(csl.clone());
        }

        if let Some(title) = &options.metadata_title {
            args.push("-M".to_string());
            args.push(format!("title={}", title));
        }

        if let Some(author) = &options.metadata_author {
            args.push("-M".to_string());
            args.push(format!("author={}", author));
        }

        // Use template if converting to HTML format and template is specified
        if matches!(options.output_format, OutputFormat::Html) {
            if let Some(template) = &options.template_path {
                args.push("--template".to_string());
                args.push(template.clone());
            }
        }

        // Set resource path for images
        if let Some(parent) = PathBuf::from(&options.input_path).parent() {
            args.push("--resource-path".to_string());
            args.push(parent.to_string_lossy().to_string());
        }

        // Execute Pandoc and capture HTML output
        let output = Command::new("pandoc")
            .args(&args)
            .output()
            .map_err(|e| LesnyError::PandocExecutionFailed(e.to_string()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(LesnyError::PandocExecutionFailed(stderr.to_string()));
        }

        // Return HTML content as string
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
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
