#[cfg(test)]
mod tests;

use std::borrow::Cow;

use crate::Context;
#[cfg(any(feature = "languages", feature = "scripts"))]
use crate::Result;
#[cfg(any(feature = "languages", feature = "scripts"))]
use crate::error::raise;

/// A builder.
///
/// It turns into ranges, which are sorted and neither overlap nor touch each other.
#[derive(Clone, Debug)]
pub struct Builder<'l> {
    #[cfg_attr(not(any(feature = "languages", feature = "scripts")), allow(dead_code))]
    context: &'l Context,
    ranges: Vec<[u32; 2]>,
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

    /// Add a language given by its BCP 47 tag.
    #[cfg(feature = "languages")]
    pub fn add_language(&mut self, name: &str) -> Result<()> {
        match self.context.language(name) {
            Some(ranges) => self.add(ranges),
            _ => raise!("found no language {name}"),
        }
        Ok(())
    }

    /// Add a script given by its ISO 15924 code.
    #[cfg(feature = "scripts")]
    pub fn add_script(&mut self, name: &str) -> Result<()> {
        match self.context.script(name) {
            Some(ranges) => self.add(ranges),
            _ => raise!("found no script {name}"),
        }
        Ok(())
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

    /// Subtract a language given by its BCP 47 tag.
    #[cfg(feature = "languages")]
    pub fn subtract_language(&mut self, name: &str) -> Result<()> {
        match self.context.language(name) {
            Some(ranges) => self.subtract(ranges),
            _ => raise!("found no language {name}"),
        }
        Ok(())
    }

    /// Subtract a script given by its ISO 15924 code.
    #[cfg(feature = "scripts")]
    pub fn subtract_script(&mut self, name: &str) -> Result<()> {
        match self.context.script(name) {
            Some(ranges) => self.subtract(ranges),
            _ => raise!("found no script {name}"),
        }
        Ok(())
    }

    /// Subtract the codepoints of a text.
    pub fn subtract_text(&mut self, text: &str) {
        self.subtract(&collect(text));
    }
}

impl From<Builder<'_>> for Vec<[u32; 2]> {
    #[inline]
    fn from(builder: Builder) -> Self {
        builder.ranges
    }
}

// Collect the codepoints of a text as ranges.
fn collect(text: &str) -> Vec<[u32; 2]> {
    text.chars()
        .map(u32::from)
        .map(|value| [value, value])
        .collect()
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
