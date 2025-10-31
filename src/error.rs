use log::error;
use thiserror::Error;

/// Comprehensive error type for the resume generator
#[derive(Error, Debug)]
pub enum ResumeError {
    #[error("Failed to read file {0}: {1}")]
    FileError(String, #[source] std::io::Error),

    #[error("Invalid language code: {0}")]
    LanguageError(String),

    #[error("LaTeX generation error: {0}")]
    LatexError(String),

    #[error("Template error: {0}")]
    TemplateError(String),

    #[error("Schema validation error: {0}")]
    ValidationError(String),

    #[error("Failed to parse YAML content: {0}")]
    YamlError(#[from] serde_yml::Error),
}

/// Result type alias for operations that can fail with ResumeError
pub type Result<T> = std::result::Result<T, ResumeError>;