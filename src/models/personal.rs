use serde::{Deserialize, Serialize};
use super::common::MultilingualText;
use crate::traits::Localizable;
use crate::error::Result;

/// Holds personal information
#[derive(Debug, Serialize, Deserialize)]
pub struct PersonalInfo {
    pub name: String,
    pub title: MultilingualText,
    pub summary: MultilingualText,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResolvedPersonalInfo {
    pub name: String,
    pub title: String,
    pub summary: String,
}

impl Localizable for PersonalInfo {
    type Output = ResolvedPersonalInfo;

    fn localize(&self, lang: &str) -> Result<Self::Output> {
        Ok(ResolvedPersonalInfo {
            name: self.name.clone(),
            title: self.title.localize(lang)?,
            summary: self.summary.localize(lang)?,
        })
    }
}