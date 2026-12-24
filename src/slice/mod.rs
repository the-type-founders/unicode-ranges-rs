#[cfg(test)]
mod tests;

use crate::error::raise;
use crate::{Builder, Context, Result};

impl Builder<'_> {
    /// Slice the codepoints as a language given by its BCP 47 tag is.
    ///
    /// A slice has the codepoints that are likely to be needed together. The slices are sorted
    /// by priority, with the one that a text is most likely to need coming first, and a
    /// codepoint belongs to one of them only. Those without any of the codepoints are left out,
    /// and so are the codepoints that the language does not have. The ranges of a slice are
    /// sorted and neither overlap nor touch each other.
    pub fn slice(&self, name: &str) -> Result<Vec<Vec<[u32; 2]>>> {
        let slices = self.context().slices(name)?;
        Ok(slices
            .iter()
            .map(|ranges| intersect(self.ranges(), ranges))
            .filter(|ranges| !ranges.is_empty())
            .collect())
    }
}

impl Context {
    // Return the slices of a language given by its BCP 47 tag.
    pub(crate) fn slices(&self, name: &str) -> Result<&'static [&'static [[u32; 2]]]> {
        match self.slices.get(&name.to_ascii_lowercase()) {
            Some(slices) => Ok(slices),
            _ => raise!("found no slices of language {name}"),
        }
    }

    // Add all slices.
    pub(crate) fn with_slices(mut self) -> Self {
        self.slices.extend(
            unicode_slices::Context::default()
                .iter()
                .map(|(language, slices)| (language.code.to_ascii_lowercase(), slices)),
        );
        self
    }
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
