// Collect the codepoints of a text as ranges.
pub(crate) fn collect(text: &str) -> Vec<[u32; 2]> {
    text.chars()
        .map(u32::from)
        .map(|value| [value, value])
        .collect()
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
