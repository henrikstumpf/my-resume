use crate::traits::Localizable;
use crate::error::Result;
use super::common::{MultilingualHyperlink, ResolvedHyperlink};
use serde::{Deserialize, Serialize};

/// Holds contact information
#[derive(Debug, Serialize, Deserialize)]
pub struct ContactInfo {
    pub address: MultilingualHyperlink,
    pub email: MultilingualHyperlink,
    pub phone: MultilingualHyperlink,
    pub linkedin: MultilingualHyperlink,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResolvedContactInfo {
    pub address: ResolvedHyperlink,
    pub email: ResolvedHyperlink,
    pub phone: ResolvedHyperlink,
    pub linkedin: ResolvedHyperlink,
}

impl Localizable for ContactInfo {
    type Output = ResolvedContactInfo;

    fn localize(&self, lang: &str) -> Result<Self::Output> {
        Ok(ResolvedContactInfo {
            address: self.address.localize(lang)?,
            email: self.email.localize(lang)?,
            phone: self.phone.localize(lang)?,
            linkedin: self.linkedin.localize(lang)?,
        })
    }
}