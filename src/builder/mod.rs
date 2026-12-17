#[cfg(test)]
mod tests;

use std::borrow::Cow;

/// A builder.
///
/// It turns into ranges, which are sorted and neither overlap nor touch each other.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Builder {
    ranges: Vec<[u32; 2]>,
}

impl Builder {
    /// Add ranges.
    ///
    /// The ranges can be given in any order and can overlap. A range whose first codepoint is
    /// above the last one is ignored.
    pub fn add(&mut self, ranges: &[[u32; 2]]) {
        self.ranges.extend_from_slice(ranges);
        normalize(&mut self.ranges);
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
}

impl From<Builder> for Vec<[u32; 2]> {
    #[inline]
    fn from(builder: Builder) -> Self {
        builder.ranges
    }
}

// Check if the ranges are sorted and do not overlap.
fn is_normalized(ranges: &[[u32; 2]]) -> bool {
    ranges.iter().all(|[start, end]| start <= end)
        && ranges.windows(2).all(|pair| pair[0][1] < pair[1][0])
}

// Sort the ranges and merge those that overlap or touch.
fn normalize(ranges: &mut Vec<[u32; 2]>) {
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
