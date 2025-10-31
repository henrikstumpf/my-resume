//! Data structures representing resume content

mod common;
mod personal;
mod contact;
mod skills;
mod events;
pub mod resume;

// Re-export commonly used types
pub use resume::ResolvedResume;
