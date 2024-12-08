use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use codes_iso_3166::part_1::CountryCode;

/// Represents multilingual text content
#[derive(Debug, Serialize, Deserialize)]
struct MultilingualText {
    de: String,
    en: String,
}

impl MultilingualText {
    fn get(&self, language: &str) -> Result<&str> {
        match language {
            "en" => Ok(&self.en),
            "de" => Ok(&self.de),
            _ => Err(ResumeError::LanguageError(language.to_string())),
        }
    }
}

/// Represents multilingual hyperlink
#[derive(Debug, Serialize, Deserialize)]
struct MultilingualHyperlink {
    name: MultilingualText,
    url: String,
}

/// Personal information section
#[derive(Debug, Serialize, Deserialize)]
struct PersonalInfo {
    name: String,
    title: MultilingualText,
    summary: MultilingualText,
    address: MultilingualHyperlink,
    email: MultilingualHyperlink,
    phone: MultilingualHyperlink,
    linkedin: MultilingualHyperlink,
}

/// Represents a skill level from 0 to 4
#[derive(Debug, Serialize, Deserialize)]
struct SkillLevel {
    level: u8,
    description: MultilingualText,
}

/// Represents a technical or soft skill or a language
#[derive(Debug, Serialize, Deserialize)]
struct Skill {
    id: String,
    name: MultilingualText,
    level: SkillLevel,
    category: String,
}

/// Represents a time period with optional end date for ongoing activities
#[derive(Debug, Serialize, Deserialize)]
struct Period {
    start: NaiveDate,
    #[serde(default)]
    end: Option<NaiveDate>
}

/// Represents an institution (company, university, etc.)
#[derive(Debug, Serialize, Deserialize)]
struct Institution {
    name: MultilingualText,
    #[serde(default)]
    department: Option<MultilingualText>,
}

/// Represents a location with alpha-2 country code
#[derive(Debug, Serialize, Deserialize)]
struct Location {
    name: String,
    country: CountryCode,
}

/// Represents an activity (professional experience, education, etc.)
#[derive(Debug, Serialize, Deserialize)]
struct Activity {
    id: String,
    category: String,
    period: Period,
    position: MultilingualText,
    institutions: Vec<Institution>,
    locations: Vec<Location>,
    descriptions: Vec<MultilingualText>
}

/// Represents the resume
#[derive(Debug, Serialize, Deserialize)]
struct Resume {
    version: u32,
    personal: PersonalInfo,
    languages: Vec<Skill>,
    skills: Vec<Skill>,
    experience: Vec<Activity>,
    education: Vec<Activity>,
}

fn main() -> Result<(), serde_yml::Error> {
    let multilingual_text = MultilingualText {
        de: String::from("Hallo"),
        en: String::from("Hello"),
    };

    // Serialize to YAML
    let yaml = serde_yml::to_string(&multilingual_text)?;
    println!("{}", yaml);

    // Deserialize YAML
    let deserialized: MultilingualText = serde_yml::from_str(&yaml)?;
    println!("{}", deserialized.get("de"));

    Ok(())
}
