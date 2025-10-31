//! A multilingual resume generator that creates LaTeX documents from YAML or JSON content.
//! 
//! This library provides functionality to:
//! - Parse and validate YAML/JSON resume content
//! - Generate LaTeX documents in multiple languages
//! - Handle different resume formats and styles

mod models;
mod schema;
mod latex;
mod error;
mod traits;

// Re-export commonly used types
pub use error::{Result, ResumeError};
pub use latex::generator::LatexGenerator;
pub use models::resume::{ResolvedResume, ResumeData};
pub use traits::Localizable;

// Version of the supported resume schema
pub const SCHEMA_VERSION: u32 = 1;