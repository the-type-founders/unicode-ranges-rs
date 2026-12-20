#[cfg(test)]
mod tests;

#[cfg(any(feature = "languages", feature = "scripts"))]
use std::collections::HashMap;

#[cfg(feature = "languages")]
use crate::builder::normalize;
use crate::error::raise;
use crate::{Builder, Item, Result, Set};

/// A context.
#[derive(Clone, Debug)]
pub struct Context {
    #[cfg(feature = "languages")]
    languages: HashMap<String, Vec<[u32; 2]>>,
    #[cfg(feature = "scripts")]
    scripts: HashMap<String, &'static [[u32; 2]]>,
}

impl Context {
    /// Resolve items into codepoints, applying them in their order.
    pub fn resolve(&self, items: &[Item]) -> Result<Builder<'_>> {
        let mut builder = Builder::new(self);
        for item in items {
            match (item.negated, &item.set) {
                (false, Set::Range(range)) => builder.add(std::slice::from_ref(range)),
                (true, Set::Range(range)) => builder.subtract(std::slice::from_ref(range)),
                #[cfg(feature = "languages")]
                (false, Set::Language(name)) => builder.add_language(name)?,
                #[cfg(feature = "languages")]
                (true, Set::Language(name)) => builder.subtract_language(name)?,
                #[cfg(not(feature = "languages"))]
                (_, Set::Language(name)) => raise!("found no language {name}"),
                #[cfg(feature = "scripts")]
                (false, Set::Script(name)) => builder.add_script(name)?,
                #[cfg(feature = "scripts")]
                (true, Set::Script(name)) => builder.subtract_script(name)?,
                #[cfg(not(feature = "scripts"))]
                (_, Set::Script(name)) => raise!("found no script {name}"),
                (negated, Set::Named(name)) => {
                    let ranges: Option<&[[u32; 2]]> = None;
                    #[cfg(feature = "languages")]
                    let ranges = ranges.or_else(|| self.language(name));
                    #[cfg(feature = "scripts")]
                    let ranges = ranges.or_else(|| self.script(name));
                    match ranges {
                        Some(ranges) if negated => builder.subtract(ranges),
                        Some(ranges) => builder.add(ranges),
                        _ => raise!("found no language or script {name}"),
                    }
                }
            }
        }
        Ok(builder)
    }

    #[cfg(feature = "languages")]
    pub(crate) fn language(&self, name: &str) -> Option<&[[u32; 2]]> {
        self.languages
            .get(&name.to_ascii_lowercase())
            .map(Vec::as_slice)
    }

    #[cfg(feature = "scripts")]
    pub(crate) fn script(&self, name: &str) -> Option<&'static [[u32; 2]]> {
        self.scripts.get(&name.to_ascii_lowercase()).copied()
    }
}

impl Default for Context {
    /// Create an instance with all languages and scripts.
    ///
    /// A language is given by what it takes to write in it, which is its letters in all cases,
    /// its numbers, its punctuation, and whitespace.
    fn default() -> Self {
        Self {
            #[cfg(feature = "languages")]
            languages: languages(),
            #[cfg(feature = "scripts")]
            scripts: scripts(),
        }
    }
}

#[cfg(feature = "languages")]
fn languages() -> HashMap<String, Vec<[u32; 2]>> {
    let context = unicode_languages::Context::default();
    let whitespace = context.iter_whitespace().collect::<Vec<_>>();
    let mut languages = HashMap::<String, Vec<[u32; 2]>>::default();
    for (language, ranges) in context
        .iter_letters()
        .chain(context.iter_numbers())
        .chain(context.iter_punctuation())
    {
        languages
            .entry(language.code.to_ascii_lowercase())
            .or_insert_with(|| whitespace.clone())
            .extend_from_slice(ranges);
    }
    languages.values_mut().for_each(normalize);
    languages
}

#[cfg(feature = "scripts")]
fn scripts() -> HashMap<String, &'static [[u32; 2]]> {
    unicode_scripts::Context::default()
        .iter()
        .map(|(script, ranges)| (script.code.to_ascii_lowercase(), ranges))
        .collect()
}
