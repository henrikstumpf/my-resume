use serde::{Deserialize, Serialize};
use super::common::MultilingualText;
use crate::error::{Result, ResumeError};
use crate::traits::Localizable;

/// Represents a skill level from 0 to 4
#[derive(Debug, Serialize, Deserialize)]
#[serde(try_from = "u8")]
pub struct SkillLevel(u8);

impl TryFrom<u8> for SkillLevel {
    type Error = ResumeError;

    fn try_from(level: u8) -> Result<Self> {
        if level <= 4 {
            Ok(SkillLevel(level))
        } else {
            Err(ResumeError::ValidationError(format!(
                "Skill level must be between 0 and 4, got {}",
                level
            )))
        }
    }
}

impl SkillLevel {
    /// Returns the numerical value of the skill level.
    pub fn numerical(&self) -> u8 {
        self.0
    }
}

/// Represents a technical or soft skill or a language
#[derive(Debug, Serialize, Deserialize)]
pub struct Skill {
    id: String,
    pub name: MultilingualText,
    pub level: SkillLevel,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResolvedSkill {
    pub id: String,
    pub name: String,
    pub level: u8,
}

impl Localizable for Skill {
    type Output = ResolvedSkill;

    fn localize(&self, lang: &str) -> Result<Self::Output> {
        Ok(ResolvedSkill {
            id: self.id.clone(),
            name: self.name.localize(lang)?,
            level: self.level.numerical(),
        })
    }
}

/// Holds all skills
#[derive(Debug, Serialize, Deserialize)]
pub struct Skills {
    pub languages: Vec<Skill>,
    pub technical: Vec<Skill>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResolvedSkills {
    pub languages: Vec<ResolvedSkill>,
    pub technical: Vec<ResolvedSkill>,
}

impl Localizable for Skills {
    type Output = ResolvedSkills;

    fn localize(&self, lang: &str) -> Result<Self::Output> {
        Ok(ResolvedSkills {
            languages: self.languages.iter().map(|s| s.localize(lang)).collect::<Result<_>>()?,
            technical: self.technical.iter().map(|s| s.localize(lang)).collect::<Result<_>>()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_skill_level_validation() {
        // Test valid skill levels
        for level in 0..=4 {
            assert!(SkillLevel::try_from(level).is_ok());
        }

        // Test invalid skill level
        assert!(SkillLevel::try_from(5).is_err());
    }
}
