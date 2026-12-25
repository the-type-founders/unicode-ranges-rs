#[cfg(test)]
mod tests;

#[cfg(feature = "slices")]
use crate::builder::intersect;
use crate::builder::normalize;
#[cfg(feature = "slices")]
use crate::error::raise;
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

impl<'l> Builder<'l> {
    /// Partition the codepoints by language given the ISO 15924 code of the script that they
    /// belong to, as [`Builder::partition_by_script`] gives them.
    ///
    /// The codepoints are partitioned in two. The first part is given by the BCP 47 tag of a
    /// language, as in `zh-Hant`, along with the codepoints that the language has, and the
    /// second part has the rest. A codepoint belongs to one part only, and none is left out.
    ///
    /// The language is one that has slices and is written in the script. Of several such
    /// languages, the one having the most of the codepoints is taken and, of several of those,
    /// the one whose tag sorts first. The first part is left out when no such language has any
    /// of the codepoints, in which case the second part has all of them.
    #[cfg(feature = "slices")]
    pub fn partition_by_language(
        &self,
        script: &str,
    ) -> (Option<(&'static str, Builder<'l>)>, Builder<'l>) {
        let context = self.context();
        let language = context
            .slices
            .values()
            .filter(|language| {
                language
                    .scripts
                    .iter()
                    .any(|other| other.eq_ignore_ascii_case(script))
            })
            .map(|language| (language, intersect(self.ranges(), &language.ranges)))
            .filter(|(_, ranges)| !ranges.is_empty())
            // The first of the largest ones is taken.
            .min_by_key(|(language, ranges)| (std::cmp::Reverse(count(ranges)), language.code));
        match language {
            Some((language, ranges)) => {
                let mut rest = self.clone();
                rest.subtract(&ranges);
                (
                    Some((language.code, Builder::with_ranges(context, ranges))),
                    rest,
                )
            }
            _ => (None, self.clone()),
        }
    }

    /// Slice the codepoints by a language given by its BCP 47 tag.
    ///
    /// The language is one that has slices, each of which has the codepoints that are likely to
    /// be needed together. The codepoints are put in the order of the slices of the language,
    /// starting from the one that a text is most likely to need, and then sliced anew. The
    /// codepoints that the language does not have come last. A codepoint belongs to one slice
    /// only, and none is left out.
    ///
    /// The slices have as many codepoints as one another, give or take one. Their number is the
    /// smallest one that leaves none with more codepoints than the size unless it is above the
    /// limit, in which case it is the limit. Neither the size nor the limit can be zero.
    #[cfg(feature = "slices")]
    pub fn slice_by_language(
        &self,
        name: &str,
        size: usize,
        limit: usize,
    ) -> Result<Vec<Builder<'l>>> {
        let context = self.context();
        let language = match context.slices(name) {
            Some(language) => language,
            _ => raise!("found no slices of language {name}"),
        };
        let mut rest = self.clone();
        rest.subtract(&language.ranges);
        let codepoints = language
            .slices
            .iter()
            .map(|ranges| intersect(self.ranges(), ranges))
            .chain(std::iter::once(rest.ranges))
            .flatten()
            .flat_map(|[start, end]| start..=end)
            .collect::<Vec<_>>();
        crate::slice::slice(context, &codepoints, size, limit)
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

// Return the number of codepoints in ranges that do not overlap.
#[cfg(feature = "slices")]
fn count(ranges: &[[u32; 2]]) -> usize {
    ranges
        .iter()
        .map(|[start, end]| (end - start + 1) as usize)
        .sum()
}
