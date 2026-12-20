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
