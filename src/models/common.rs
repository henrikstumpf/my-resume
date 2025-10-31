use serde::{Deserialize, Serialize};
use crate::error::{ResumeError, Result};
use crate::traits::Localizable;

/// Represents multilingual text content
#[derive(Debug, Serialize, Deserialize)]
pub struct MultilingualText {
    de: String,
    en: String,
}

impl MultilingualText {
    /// Retrieve the text in the required language
    pub fn get(&self, language: &str) -> Result<&str> {
        match language {
            "en" => Ok(&self.en),
            "de" => Ok(&self.de),
            _ => Err(ResumeError::LanguageError(language.to_string())),
        }
    }
}

impl Localizable for MultilingualText {
    type Output = String;

    fn localize(&self, lang: &str) -> Result<Self::Output> {
        self.get(lang).map(|s| s.to_string())
    }
}

/// Represents multilingual hyperlink
#[derive(Debug, Serialize, Deserialize)]
pub struct MultilingualHyperlink {
    text: MultilingualText,
    url: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResolvedHyperlink {
    pub text: String,
    pub url: String,
}

impl Localizable for MultilingualHyperlink {
    type Output = ResolvedHyperlink;

    fn localize(&self, lang: &str) -> Result<Self::Output> {
        Ok(ResolvedHyperlink {
            text: self.text.localize(lang)?,
            url: self.url.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test helpers module to reduce code duplication in tests
    mod helpers {
        use super::*;

        /// Creates a sample multilingual text for testing
        pub fn create_multilingual_text(de: &str, en: &str) -> MultilingualText {
            MultilingualText {
                de: de.to_string(),
                en: en.to_string(),
            }
        }
    }

    #[test]
    fn test_multilingual_text_retrieval() {
        let text: MultilingualText =
            helpers::create_multilingual_text("Hallo, Welt!", "Hello, World!");

        // Test valid language codes
        assert_eq!(text.get("de").unwrap(), "Hallo, Welt!");
        assert_eq!(text.get("en").unwrap(), "Hello, World!");

        // Test invalid language code
        assert!(text.get("fr").is_err());
    }
}