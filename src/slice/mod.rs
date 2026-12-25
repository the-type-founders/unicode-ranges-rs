#[cfg(test)]
mod tests;

use crate::builder::{intersect, normalize};
use crate::{Builder, Context};

// A language with slices.
#[derive(Clone, Debug)]
pub(crate) struct Language {
    // The BCP 47 tag as it is written.
    code: &'static str,
    // The ISO 15924 codes of the scripts that the language is written in.
    scripts: &'static [&'static str],
    // The codepoints of all the slices.
    ranges: Vec<[u32; 2]>,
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
                (Some((language.code, Builder::with(context, ranges))), rest)
            }
            _ => (None, self.clone()),
        }
    }
}

impl Context {
    // Add all slices.
    pub(crate) fn with_slices(mut self) -> Self {
        self.slices.extend(
            unicode_slices::Context::default()
                .iter()
                .map(|(language, slices)| {
                    let mut ranges = slices.concat();
                    normalize(&mut ranges);
                    let language = Language {
                        code: language.code,
                        scripts: language.scripts,
                        ranges,
                    };
                    (language.code.to_ascii_lowercase(), language)
                }),
        );
        self
    }
}

// Return the number of codepoints in ranges that do not overlap.
fn count(ranges: &[[u32; 2]]) -> usize {
    ranges
        .iter()
        .map(|[start, end]| (end - start + 1) as usize)
        .sum()
}
