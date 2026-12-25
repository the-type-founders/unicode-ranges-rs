#[cfg(test)]
mod tests;

use crate::error::raise;
use crate::range::normalize;
use crate::{Builder, Context, Result};

// A language with slices.
#[derive(Clone, Debug)]
pub(crate) struct Language {
    // The BCP 47 tag as it is written.
    pub(crate) code: &'static str,
    // The ISO 15924 codes of the scripts that the language is written in.
    pub(crate) scripts: &'static [&'static str],
    // The codepoints of all the slices.
    pub(crate) ranges: Vec<[u32; 2]>,
    // The slices sorted by priority.
    pub(crate) slices: &'static [&'static [[u32; 2]]],
}

impl<'l> Builder<'l> {
    /// Partition the codepoints by script.
    ///
    /// Each script is given by its ISO 15924 code, as in `Latn`, along with the codepoints that
    /// it has. The scripts are sorted by code, and those without any of the codepoints are left
    /// out. A codepoint belongs to one script only, and none is left out, since those that are
    /// common to scripts, inherited, and unknown belong to `Zyyy`, `Zinh`, and `Zzzz`,
    /// respectively.
    pub fn partition_by_script(&self) -> Vec<(&'static str, Builder<'l>)> {
        let context = self.context();
        let mut scripts = context
            .scripts
            .values()
            .map(|(code, ranges)| (*code, intersect(self.ranges(), ranges)))
            .filter(|(_, ranges)| !ranges.is_empty())
            .map(|(code, ranges)| (code, Builder::with_ranges(context, ranges)))
            .collect::<Vec<_>>();
        scripts.sort_unstable_by_key(|(code, _)| *code);
        scripts
    }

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
        slice(context, &codepoints, size, limit)
    }

    // Create an instance given ranges that are sorted and neither overlap nor touch each other.
    #[inline]
    fn with_ranges(context: &'l Context, ranges: Vec<[u32; 2]>) -> Self {
        Self { context, ranges }
    }

    // Return the ranges.
    #[inline]
    fn ranges(&self) -> &[[u32; 2]] {
        &self.ranges
    }
}

impl Context {
    // Return a language with slices given by its BCP 47 tag if any.
    pub(crate) fn slices(&self, name: &str) -> Option<&Language> {
        self.slices.get(&name.to_ascii_lowercase())
    }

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
                        slices,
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

// Return what two sets of ranges have in common, each being sorted and not overlapping. The
// result is sorted, and its ranges neither overlap nor touch each other if those of the first
// set do not.
fn intersect(one: &[[u32; 2]], other: &[[u32; 2]]) -> Vec<[u32; 2]> {
    let mut result: Vec<[u32; 2]> = vec![];
    let (mut i, mut j) = (0, 0);
    while i < one.len() && j < other.len() {
        let start = one[i][0].max(other[j][0]);
        let end = one[i][1].min(other[j][1]);
        if start <= end {
            // The ranges of the second set might touch each other.
            match result.last_mut() {
                Some(last) if last[1] + 1 == start => last[1] = end,
                _ => result.push([start, end]),
            }
        }
        // The one that ends first has nothing else in common.
        if one[i][1] < other[j][1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    result
}

// Slice codepoints given in the order of their priority into ones that have as many codepoints
// as one another, give or take one. The number of slices is the smallest one that leaves none
// with more codepoints than the size unless it is above the limit, in which case it is the limit.
fn slice<'l>(
    context: &'l Context,
    codepoints: &[u32],
    size: usize,
    limit: usize,
) -> Result<Vec<Builder<'l>>> {
    if size == 0 {
        raise!("found a size of zero");
    }
    if limit == 0 {
        raise!("found a limit of zero");
    }
    let count = codepoints.len().div_ceil(size).min(limit);
    let mut slices = Vec::with_capacity(count);
    let mut rest = codepoints;
    for index in 0..count {
        // The first ones take what is left over.
        let size = codepoints.len() / count + usize::from(index < codepoints.len() % count);
        let (slice, other) = rest.split_at(size);
        rest = other;
        let mut ranges = slice.iter().map(|value| [*value, *value]).collect();
        normalize(&mut ranges);
        slices.push(Builder::with_ranges(context, ranges));
    }
    Ok(slices)
}
