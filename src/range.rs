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
pub(crate) fn is_normalized(ranges: &[[u32; 2]]) -> bool {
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
