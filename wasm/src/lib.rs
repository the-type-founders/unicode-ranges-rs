//! Encoding of Unicode codepoints in WebAssembly.
//!
//! It gives the encoding of codepoints as data from the package `unicode-ranges` and nothing else.

// The tests run in a browser.
#[cfg(all(test, target_arch = "wasm32"))]
mod tests;

use wasm_bindgen::JsError;
use wasm_bindgen::prelude::wasm_bindgen;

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
