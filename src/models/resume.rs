use serde::{Deserialize, Serialize};
use std::path::Path;
use std::ffi::OsStr;
use crate::error::{Result, ResumeError};
use crate::traits::Localizable;
use super::personal::{PersonalInfo, ResolvedPersonalInfo};
use super::contact::{ContactInfo, ResolvedContactInfo};
use super::events::{Event, ResolvedEvent};
use super::skills::{Skills, ResolvedSkills};

/// Main resume structure
#[derive(Debug, Serialize, Deserialize)]
pub struct ResumeData {
    pub version: u32,
    pub personal: PersonalInfo,
    pub contact: ContactInfo,
    pub skills: Skills,
    pub experience: Vec<Event>,
    pub education: Vec<Event>,
}

impl ResumeData {
    /// Create a new Resume instance from a YAML file
    pub fn from_file(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| ResumeError::FileError(path.to_string_lossy().to_string(), e))?;

        match path.extension().and_then(OsStr::to_str) {
            Some("yaml") | Some("yml") => Self::from_yaml(&content),
            // Some("json") => Self::from_json(&content),
            Some(ext) => Err(ResumeError::ValidationError(format!(
                "Unsupported file extension: {}",
                ext
            ))),
            None => Err(ResumeError::ValidationError(
                "File has no extension".to_string(),
            )),
        }
    }

    /// Create a new Resume instance from YAML
    pub fn from_yaml(yaml: &str) -> Result<Self> {
        let resume: ResumeData = serde_yml::from_str(yaml).map_err(ResumeError::YamlError)?;
        Self::validate(resume)
    }

    // /// Create a new Resume instance from JSON content
    // pub fn from_json(json: &str) -> Result<Self> {
    //     let resume: ResumeData = serde_json::from_str(json).map_err(ResumeError::YamlError)?; // Reuse YamlError variant or create JsonError variant
    //     Self::validate(resume)
    // }

    /// Validate schema version
    fn validate(resume: ResumeData) -> Result<Self> {
        if resume.version != crate::SCHEMA_VERSION {
            Err(ResumeError::ValidationError(format!(
                "Unsupported schema version: {}",
                resume.version
            )))
        } else {
            Ok(resume)
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResolvedResume {
    pub version: u32,
    pub personal: ResolvedPersonalInfo,
    pub contact: ResolvedContactInfo,
    pub skills: ResolvedSkills,
    pub experience: Vec<ResolvedEvent>,
    pub education: Vec<ResolvedEvent>,
} 

impl Localizable for ResumeData {
    type Output = ResolvedResume;

    fn localize(&self, lang: &str) -> Result<Self::Output> {
        Ok(ResolvedResume {
            version: self.version,
            personal: self.personal.localize(lang)?,
            contact: self.contact.localize(lang)?,
            skills: self.skills.localize(lang)?,
            experience: self.experience.iter().map(|e| e.localize(lang)).collect::<Result<_>>()?,
            education: self.education.iter().map(|e| e.localize(lang)).collect::<Result<_>>()?,
        })
    }
}