#[cfg(test)]
mod tests;

use std::borrow::Cow;

use crate::error::raise;
use crate::{Context, Item, Result, Set};

/// A builder.
///
/// It turns into ranges, which are sorted and neither overlap nor touch each other.
#[derive(Clone, Debug)]
pub struct Builder<'l> {
    context: &'l Context,
    pub(crate) ranges: Vec<[u32; 2]>,
}

impl<'l> Builder<'l> {
    /// Create an instance.
    #[inline]
    pub fn new(context: &'l Context) -> Self {
        Self {
            context,
            ranges: Default::default(),
        }
    }

    /// Add ranges.
    ///
    /// The ranges can be given in any order and can overlap. A range whose first codepoint is
    /// above the last one is ignored.
    pub fn add(&mut self, ranges: &[[u32; 2]]) {
        self.ranges.extend_from_slice(ranges);
        normalize(&mut self.ranges);
    }

    /// Add the codepoints of a text.
    pub fn add_text(&mut self, text: &str) {
        self.add(&collect(text));
    }

    /// Subtract ranges.
    ///
    /// The ranges can be given in any order and can overlap. A range whose first codepoint is
    /// above the last one is ignored.
    pub fn subtract(&mut self, ranges: &[[u32; 2]]) {
        // The ranges of languages and scripts need no work.
        let other = if is_normalized(ranges) {
            Cow::Borrowed(ranges)
        } else {
            let mut ranges = ranges.to_vec();
            normalize(&mut ranges);
            Cow::Owned(ranges)
        };
        let mut result = Vec::with_capacity(self.ranges.len());
        let mut index = 0;
        for &[mut start, end] in &self.ranges {
            // Skip those lying before, which lie before the rest as well.
            while index < other.len() && other[index][1] < start {
                index += 1;
            }
            let mut covered = false;
            for &[lower, upper] in &other[index..] {
                // The rest lies beyond.
                if end < lower {
                    break;
                }
                if start < lower {
                    result.push([start, lower - 1]);
                }
                if end <= upper {
                    covered = true;
                    break;
                }
                start = upper + 1;
            }
            if !covered {
                result.push([start, end]);
            }
        }
        self.ranges = result;
    }

    /// Subtract the codepoints of a text.
    pub fn subtract_text(&mut self, text: &str) {
        self.subtract(&collect(text));
    }

    // Apply an item.
    pub(crate) fn apply(&mut self, item: &Item) -> Result<()> {
        let context = self.context();
        let ranges = match &item.set {
            Set::Range(range) => std::slice::from_ref(range),
            Set::Language(name) => context.language(name)?,
            Set::Script(name) => context.script(name)?,
            Set::Named(name) => match context.language(name).or_else(|_| context.script(name)) {
                Ok(ranges) => ranges,
                _ => raise!("found no language or script {name}"),
            },
        };
        if item.negated {
            self.subtract(ranges);
        } else {
            self.add(ranges);
        }
        Ok(())
    }

    // Return the context.
    #[inline]
    pub(crate) fn context(&self) -> &'l Context {
        self.context
    }

    // Create an instance given ranges that are sorted and neither overlap nor touch each other.
    #[cfg(any(feature = "scripts", feature = "slices"))]
    #[inline]
    pub(crate) fn with_ranges(context: &'l Context, ranges: Vec<[u32; 2]>) -> Self {
        Self { context, ranges }
    }

    // Return the ranges.
    #[cfg(any(feature = "scripts", feature = "slices"))]
    #[inline]
    pub(crate) fn ranges(&self) -> &[[u32; 2]] {
        &self.ranges
    }
}

impl From<Builder<'_>> for Vec<[u32; 2]> {
    #[inline]
    fn from(builder: Builder) -> Self {
        builder.ranges
    }
}

// Collect the codepoints of a text as ranges.
pub(crate) fn collect(text: &str) -> Vec<[u32; 2]> {
    text.chars()
        .map(u32::from)
        .map(|value| [value, value])
        .collect()
}

// Return what two sets of ranges have in common, each being sorted and not overlapping. The
// result is sorted, and its ranges neither overlap nor touch each other if those of the first
// set do not.
#[cfg(any(feature = "scripts", feature = "slices"))]
pub(crate) fn intersect(one: &[[u32; 2]], other: &[[u32; 2]]) -> Vec<[u32; 2]> {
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

// Check if the ranges are sorted and do not overlap.
fn is_normalized(ranges: &[[u32; 2]]) -> bool {
    ranges.iter().all(|[start, end]| start <= end)
        && ranges.windows(2).all(|pair| pair[0][1] < pair[1][0])
}

// Sort the ranges and merge those that overlap or touch.
pub(crate) fn normalize(ranges: &mut Vec<[u32; 2]>) {
    ranges.retain(|[start, end]| start <= end);
    ranges.sort_unstable();
    let mut count = 0;
    for index in 0..ranges.len() {
        let [start, end] = ranges[index];
        if count > 0 && start <= ranges[count - 1][1].saturating_add(1) {
            ranges[count - 1][1] = ranges[count - 1][1].max(end);
        } else {
            ranges[count] = [start, end];
            count += 1;
        }
    }
    ranges.truncate(count);
}
