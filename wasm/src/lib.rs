//! Resolution and encoding of Unicode codepoints in WebAssembly.
//!
//! It gives the encoding of codepoints as data from the package `unicode-ranges` and the value of
//! `unicode-range` in CSS for items and nothing else.

// The tests run in a browser.
#[cfg(all(test, target_arch = "wasm32"))]
mod tests;

use unicode_ranges::Context;
use wasm_bindgen::JsError;
use wasm_bindgen::prelude::wasm_bindgen;

/// Expand items separated by commas, or data, into the value of `unicode-range` in CSS.
///
/// The items are codepoints and ranges of codepoints, since languages and scripts are not
/// available. The value is as in `U+20-7E, U+A0`, which cannot be empty, and hence items without
/// codepoints are an error.
#[wasm_bindgen(js_name = expand)]
pub fn expand(items: &str) -> Result<String, JsError> {
    let items = unicode_ranges::parse(items)?;
    let ranges: Vec<[u32; 2]> = Context::default().resolve(&items)?.into();
    if ranges.is_empty() {
        return Err(JsError::new("found no codepoints"));
    }
    let ranges: Vec<_> = ranges
        .into_iter()
        .map(|[start, end]| match start == end {
            true => format!("U+{start:X}"),
            _ => format!("U+{start:X}-{end:X}"),
        })
        .collect();
    Ok(ranges.join(", "))
}

/// Encode ranges as data.
///
/// The ranges are given by their first and last codepoints one after another, as in
/// `[0x20, 0x7e, 0xa0, 0xff]`.
#[wasm_bindgen(js_name = encode)]
pub fn encode(ranges: &[u32]) -> Result<String, JsError> {
    let (ranges, rest) = ranges.as_chunks::<2>();
    if !rest.is_empty() {
        return Err(JsError::new("found an incomplete range"));
    }
    Ok(unicode_ranges::encode(ranges))
}

/// Encode the codepoints of a text as data.
#[wasm_bindgen(js_name = encodeText)]
pub fn encode_text(text: &str) -> String {
    unicode_ranges::encode_text(text)
}
