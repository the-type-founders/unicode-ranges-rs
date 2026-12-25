#[cfg(test)]
mod tests;

use std::collections::HashMap;

use crate::error::raise;
use crate::{Builder, Item, Result};

/// A context.
#[derive(Clone, Debug)]
pub struct Context {
    pub(crate) languages: HashMap<String, Vec<[u32; 2]>>,
    // The scripts by their codes in lowercase, each with its code as it is written.
    pub(crate) scripts: HashMap<String, (&'static str, &'static [[u32; 2]])>,
    #[cfg(feature = "slices")]
    // The languages with slices by their tags in lowercase.
    pub(crate) slices: HashMap<String, crate::slice::Language>,
}

impl Context {
    /// Resolve items into codepoints, applying them in their order.
    pub fn resolve(&self, items: &[Item]) -> Result<Builder<'_>> {
        let mut builder = Builder::new(self);
        for item in items {
            builder.apply(item)?;
        }
        Ok(builder)
    }

    // Return the codepoints of a language given by its BCP 47 tag.
    pub(crate) fn language(&self, name: &str) -> Result<&[[u32; 2]]> {
        match self.languages.get(&name.to_ascii_lowercase()) {
            Some(ranges) => Ok(ranges),
            _ => raise!("found no language {name}"),
        }
    }

    // Return the codepoints of a script given by its ISO 15924 code.
    pub(crate) fn script(&self, name: &str) -> Result<&'static [[u32; 2]]> {
        match self.scripts.get(&name.to_ascii_lowercase()) {
            Some((_, ranges)) => Ok(ranges),
            _ => raise!("found no script {name}"),
        }
    }
}

impl Default for Context {
    /// Create an instance with all languages, scripts, and slices, which come with the features
    /// `languages`, `scripts`, and `slices`, respectively.
    ///
    /// A language is given by what it takes to write in it, which is its letters in all cases,
    /// its numbers, its punctuation, and whitespace.
    fn default() -> Self {
        let context = Self {
            languages: Default::default(),
            scripts: Default::default(),
            #[cfg(feature = "slices")]
            slices: Default::default(),
        };
        #[cfg(feature = "languages")]
        let context = context.with_languages();
        #[cfg(feature = "scripts")]
        let context = context.with_scripts();
        #[cfg(feature = "slices")]
        let context = context.with_slices();
        context
    }
}
