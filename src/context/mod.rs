#[cfg(test)]
mod tests;

use std::collections::HashMap;

use crate::error::raise;
use crate::{Builder, Item, Result, Set};

/// A context.
#[derive(Clone, Debug)]
pub struct Context {
    languages: HashMap<String, &'static [[u32; 2]]>,
    scripts: HashMap<String, &'static [[u32; 2]]>,
}

impl Context {
    /// Resolve items into codepoints, applying them in their order.
    pub fn resolve(&self, items: &[Item]) -> Result<Builder> {
        let mut builder = Builder::default();
        for item in items {
            let other = match item.set {
                Set::Range(ref range) => std::slice::from_ref(range),
                Set::Language(ref name) => match self.language(name) {
                    Some(ranges) => ranges,
                    _ => raise!("found no language {name}"),
                },
                Set::Script(ref name) => match self.script(name) {
                    Some(ranges) => ranges,
                    _ => raise!("found no script {name}"),
                },
                Set::Named(ref name) => match self.language(name).or_else(|| self.script(name)) {
                    Some(ranges) => ranges,
                    _ => raise!("found no language or script {name}"),
                },
            };
            if item.negated {
                builder.subtract(other);
            } else {
                builder.add(other);
            }
        }
        Ok(builder)
    }

    fn language(&self, name: &str) -> Option<&'static [[u32; 2]]> {
        self.languages.get(&name.to_ascii_lowercase()).copied()
    }

    fn script(&self, name: &str) -> Option<&'static [[u32; 2]]> {
        self.scripts.get(&name.to_ascii_lowercase()).copied()
    }
}

impl Default for Context {
    /// Create an instance with all languages and scripts.
    fn default() -> Self {
        Self {
            languages: unicode_languages::Context::default()
                .iter()
                .map(|(language, ranges)| (language.code.to_ascii_lowercase(), ranges))
                .collect(),
            scripts: unicode_scripts::Context::default()
                .iter()
                .map(|(script, ranges)| (script.code.to_ascii_lowercase(), ranges))
                .collect(),
        }
    }
}
