use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn encode() {
    assert_eq!(super::encode(&[]).ok().as_deref(), Some("base64:"));
    assert_eq!(
        super::encode(&[0x20, 0x7e]).ok().as_deref(),
        Some("base64:IF4"),
    );
    assert_eq!(
        super::encode(&[0xa0, 0xff, 0x20, 0x7e]).ok(),
        Some(unicode_ranges::encode(&[[0x20, 0x7e], [0xa0, 0xff]])),
    );
    assert!(super::encode(&[0x20]).is_err());
    assert!(super::encode(&[0x20, 0x7e, 0xa0]).is_err());
}

#[wasm_bindgen_test]
fn encode_text() {
    assert_eq!(super::encode_text(""), "base64:");
    assert_eq!(
        super::encode_text("Hello, world!"),
        "base64:IAEJABoAGgEFAAEAAQADAA",
    );
}

#[wasm_bindgen_test]
fn expand() {
    assert_eq!(
        super::expand("20-7e,a0").ok().as_deref(),
        Some("U+20-7E, U+A0"),
    );
    assert_eq!(
        super::expand("a0,20-7e,!41-5a,1f600").ok().as_deref(),
        Some("U+20-40, U+5B-7E, U+A0, U+1F600"),
    );
    assert_eq!(
        super::expand(&super::encode_text("Hi!")).ok().as_deref(),
        Some("U+21, U+48, U+69"),
    );
    assert!(super::expand("a0,!a0").is_err());
    assert!(super::expand("language:de").is_err());
    assert!(super::expand("script:latn").is_err());
    assert!(super::expand("2x").is_err());
}
