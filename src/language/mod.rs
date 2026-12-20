#[cfg(test)]
mod tests;

use crate::builder::normalize;
use crate::{Builder, Context, Result};

impl Builder<'_> {
    /// Add a language given by its BCP 47 tag.
    pub fn add_language(&mut self, name: &str) -> Result<()> {
        let ranges = self.context().language(name)?;
        self.add(ranges);
        Ok(())
    }

    /// Subtract a language given by its BCP 47 tag.
    pub fn subtract_language(&mut self, name: &str) -> Result<()> {
        let ranges = self.context().language(name)?;
        self.subtract(ranges);
        Ok(())
    }
}

impl Context {
    // Add all languages.
    pub(crate) fn with_languages(mut self) -> Self {
        let context = unicode_languages::Context::default();
        let whitespace = context.iter_whitespace().collect::<Vec<_>>();
        for (language, ranges) in context
            .iter_letters()
            .chain(context.iter_numbers())
            .chain(context.iter_punctuation())
        {
            self.languages
                .entry(language.code.to_ascii_lowercase())
                .or_insert_with(|| whitespace.clone())
                .extend_from_slice(ranges);
        }
        self.languages.values_mut().for_each(normalize);
        self
    }
}
