#[cfg(test)]
mod tests;

use base64ct::{Base64UrlUnpadded, Encoding};

use crate::Result;
use crate::error::raise;

pub const PREFIX: &str = "base64:";

// The last codepoint in Unicode.
const LAST_CODEPOINT: u32 = 0x10ffff;

/// Decode data as ranges.
///
/// The data are what [`encode`] gives, and nothing else is accepted so that the same codepoints
/// cannot be given in more than one way. The ranges are sorted and neither overlap nor touch each
/// other.
pub fn decode(data: &str) -> Result<Vec<[u32; 2]>> {
    let Some(Ok(data)) = data.strip_prefix(PREFIX).map(Base64UrlUnpadded::decode_vec) else {
        raise!("found malformed data {data}");
    };
    let mut ranges = vec![];
    let mut data = data.as_slice();
    // The first codepoint that the next range can start with.
    let mut first = Some(0);
    while !data.is_empty() {
        let range = first.and_then(|first: u32| {
            let start = first.checked_add(read(&mut data)?)?;
            let end = start.checked_add(read(&mut data)?)?;
            (end <= LAST_CODEPOINT).then_some([start, end])
        });
        let Some([start, end]) = range else {
            raise!("found malformed data");
        };
        ranges.push([start, end]);
        // Ranges do not touch each other.
        first = end.checked_add(2);
    }
    Ok(ranges)
}

/// Encode ranges as data.
///
/// The ranges can be given in any order and can overlap. A range whose first codepoint is above
/// the last one is ignored, and so is what lies beyond the last codepoint of Unicode. The same
/// codepoints give the same data however they are given.
pub fn encode(ranges: &[[u32; 2]]) -> String {
    let mut ranges = ranges
        .iter()
        .filter(|[start, _]| *start <= LAST_CODEPOINT)
        .map(|[start, end]| [*start, (*end).min(LAST_CODEPOINT)])
        .collect::<Vec<_>>();
    crate::range::normalize(&mut ranges);
    let mut data = Vec::with_capacity(2 * ranges.len());
    let mut first = 0;
    for [start, end] in ranges {
        write(&mut data, start - first);
        write(&mut data, end - start);
        first = end + 2;
    }
    let mut value = String::from(PREFIX);
    value.push_str(&Base64UrlUnpadded::encode_string(&data));
    value
}

/// Encode the codepoints of a text as data.
///
/// The codepoints are taken as they are. The same codepoints give the same data however they are
/// ordered or repeated in the text.
pub fn encode_text(text: &str) -> String {
    encode(&crate::range::collect(text))
}

// Read a number, which is in groups of seven bits starting from the lowest ones, with the
// highest bit of a byte telling if there is more. It is to be in as few bytes as it takes.
fn read(data: &mut &[u8]) -> Option<u32> {
    let mut value = 0;
    // The last codepoint takes three bytes.
    for shift in [0, 7, 14] {
        let (&byte, rest) = data.split_first()?;
        *data = rest;
        value |= u32::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return (byte != 0 || shift == 0).then_some(value);
        }
    }
    None
}

// Write a number as it is read.
fn write(data: &mut Vec<u8>, mut value: u32) {
    while value > 0x7f {
        data.push(value as u8 | 0x80);
        value >>= 7;
    }
    data.push(value as u8);
}
