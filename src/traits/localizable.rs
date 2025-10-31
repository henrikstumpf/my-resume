use crate::error::Result;

pub trait Localizable {
    type Output;
    fn localize(&self, lang: &str) -> Result<Self::Output>;
}