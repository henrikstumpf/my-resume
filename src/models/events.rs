use chrono::{Datelike, NaiveDate};
use codes_iso_3166::part_1::CountryCode;
use serde::{Deserialize, Serialize};
use super::common::MultilingualText;
use crate::traits::Localizable;
use crate::error::Result;

/// Represents a time period with optional end date for ongoing activities
#[derive(Debug, Serialize, Deserialize)]
pub struct Period {
    start: NaiveDate,
    #[serde(default)]
    end: Option<NaiveDate>,
}

impl Period {
    /// Format a date for the given language
    fn format_date(&self, date: &NaiveDate, language: &str) -> String {
        match language {
            "de" => format!("{:02}.{:02}.{}", date.day(), date.month(), date.year()),
            "en" => format!("{:02}/{:02}/{}", date.month(), date.day(), date.year()),
            _ => todo!(),
        }
    }

    /// Format a period for the given language
    pub fn format(&self, language: &str) -> String {
        let start = self.format_date(&self.start, language);
        match self.end {
            Some(end) => format!("{} - {}", start, self.format_date(&end, language)),
            None => match language {
                "de" => format!("{} - Heute", start),
                "en" => format!("{} - Ongoing", start),
                _ => todo!(),
            },
        }
    }
}

impl Localizable for Period {
    type Output = String;

    fn localize(&self, lang: &str) -> Result<Self::Output> {
        Ok(self.format(lang))
    }
}

/// Represents an institution (company, university, etc.)
#[derive(Debug, Serialize, Deserialize)]
pub struct Institution {
    pub name: MultilingualText,
    #[serde(default)]
    pub department: Option<MultilingualText>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResolvedInstitution {
    pub name: String,
    #[serde(default)]
    pub department: Option<String>,
}

impl Localizable for Institution {
    type Output = ResolvedInstitution;

    fn localize(&self, lang: &str) -> Result<Self::Output> {
        Ok(ResolvedInstitution {
            name: self.name.localize(lang)?,
            department: self.department.as_ref().map(|d| d.localize(lang)).transpose()?,
        })
    }
}

/// Represents a location with alpha-2 country code
#[derive(Debug, Serialize, Deserialize)]
pub struct Location {
    pub name: MultilingualText,
    pub country: CountryCode,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResolvedLocation {
    pub name: String,
    pub country: CountryCode,
}

impl Localizable for Location {
    type Output = ResolvedLocation;

    fn localize(&self, lang: &str) -> Result<Self::Output> {
        Ok(ResolvedLocation {
            name: self.name.localize(lang)?,
            country: self.country.clone(),
        })
    }
}

/// Represents a detail on the activity
#[derive(Debug, Serialize, Deserialize)]
pub struct Detail {
    id: String,
    pub text: MultilingualText,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResolvedDetail {
    id: String,
    pub text: String,
}

impl Localizable for Detail {
    type Output = ResolvedDetail;

    fn localize(&self, lang: &str) -> Result<Self::Output> {
        Ok(ResolvedDetail {
            id: self.id.clone(),
            text: self.text.localize(lang)?,
        })
    }
}

/// Represents an activity (professional experience, education, etc.)
#[derive(Debug, Serialize, Deserialize)]
pub struct Event {
    id: String,
    pub period: Period,
    pub position: MultilingualText,
    pub institution: Institution,
    pub location: Location,
    pub details: Vec<Detail>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResolvedEvent {
    id: String,
    pub period: String,
    pub position: String,
    pub institution: ResolvedInstitution,
    pub location: ResolvedLocation,
    pub details: Vec<ResolvedDetail>,
}

impl Localizable for Event {
    type Output = ResolvedEvent;

    fn localize(&self, lang: &str) -> Result<Self::Output> {
        Ok(ResolvedEvent {
            id: self.id.clone(),
            period: self.period.localize(lang)?,
            position: self.position.localize(lang)?,
            institution: self.institution.localize(lang)?,
            location: self.location.localize(lang)?,
            details: self.details.iter().map(|d| d.localize(lang)).collect::<Result<_>>()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    // Test helpers module to reduce code duplication in tests
    mod helpers {
        use super::*;

        /// Creates a sample period for testing
        pub fn create_period(start: &str, end: Option<&str>) -> Period {
            Period {
                start: NaiveDate::parse_from_str(start, "%Y-%m-%d").unwrap(),
                end: end.map(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").unwrap()),
            }
        }
    }

    #[test]
    fn test_period_formatting() {
        let period: Period = helpers::create_period("1879-03-14", Some("1955-04-18"));

        // Test German formatting
        //assert_eq!(period.format("de"), "März 1879 - Apr. 1955");
        assert_eq!(period.format("de"), "14.03.1879 - 18.04.1955");

        // Test English formatting
        //assert_eq!(period.format("en"), "Mar. 1913 - Apr. 1960");
        assert_eq!(period.format("en"), "03/14/1879 - 04/18/1955");

        // Test ongoing period
        let ongoing = helpers::create_period("1999-12-31", None);
        //assert_eq!(ongoing.format("de"), "Okt. 2024 - Heute");
        //assert_eq!(ongoing.format("en"), "Oct. 2024 - Ongoing");
        assert_eq!(ongoing.format("de"), "31.12.1999 - Heute");
        assert_eq!(ongoing.format("en"), "12/31/1999 - Ongoing");
    }
}
