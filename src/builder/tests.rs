use super::Builder;
use crate::Context;

type Ranges = &'static [[u32; 2]];

#[test]
fn add() {
    let cases: [(Ranges, Ranges, Ranges); 8] = [
        (&[], &[], &[]),
        (&[], &[[0x20, 0x7e]], &[[0x20, 0x7e]]),
        (&[[0x20, 0x7e]], &[], &[[0x20, 0x7e]]),
        // The ranges that overlap or touch are merged.
        (&[[0x20, 0x7e]], &[[0x30, 0xa0]], &[[0x20, 0xa0]]),
        (&[[0x20, 0x7e]], &[[0x7f, 0x7f]], &[[0x20, 0x7f]]),
        (
            &[[0x20, 0x7e]],
            &[[0x80, 0xff]],
            &[[0x20, 0x7e], [0x80, 0xff]],
        ),
        (
            &[[0x80, 0xff]],
            &[[0x30, 0x39], [0x20, 0x7e]],
            &[[0x20, 0x7e], [0x80, 0xff]],
        ),
        (
            &[[0, u32::MAX]],
            &[[0x20, 0x20], [u32::MAX, u32::MAX]],
            &[[0, u32::MAX]],
        ),
    ];
    let context = Context::default();
    for (ranges, other, expected) in cases {
        let mut builder = Builder::new(&context);
        builder.add(ranges);
        builder.add(other);
        assert_eq!(Vec::from(builder), expected);
    }
}

#[test]
fn add_text() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    builder.add_text("");
    assert!(Vec::from(builder.clone()).is_empty());
    // The codepoints are taken as they are, in any order and with repetitions.
    builder.add_text("cabbage");
    assert_eq!(
        Vec::from(builder.clone()),
        [[0x61, 0x63], [0x65, 0x65], [0x67, 0x67]]
    );
    builder.add_text("fd");
    assert_eq!(Vec::from(builder.clone()), [[0x61, 0x67]]);
    // A text beyond the Basic Multilingual Plane gives its codepoints and not its surrogates.
    builder.add_text("Ä😀");
    assert_eq!(
        Vec::from(builder),
        [[0x61, 0x67], [0xc4, 0xc4], [0x1f600, 0x1f600]]
    );
}

#[test]
fn add_unsorted() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    // A range whose first codepoint is above the last one is ignored.
    builder.add(&[
        [0x80, 0xff],
        [0x7e, 0x20],
        [0x30, 0x39],
        [0x20, 0x7e],
        [0x3a, 0x40],
    ]);
    assert_eq!(Vec::from(builder.clone()), [[0x20, 0x7e], [0x80, 0xff]]);
    builder.add(&[[0x7f, 0x7f]]);
    assert_eq!(Vec::from(builder), [[0x20, 0xff]]);
}

#[test]
fn subtract() {
    let cases: [(Ranges, Ranges, Ranges); 12] = [
        (&[], &[], &[]),
        (&[], &[[0x20, 0x7e]], &[]),
        (&[[0x20, 0x7e]], &[], &[[0x20, 0x7e]]),
        (&[[0x20, 0x7e]], &[[0x20, 0x7e]], &[]),
        (&[[0x20, 0x7e]], &[[0, 0x10ffff]], &[]),
        (&[[0x20, 0x7e]], &[[0, 0x1f], [0x7f, 0xff]], &[[0x20, 0x7e]]),
        (
            &[[0x20, 0x7e]],
            &[[0x30, 0x39]],
            &[[0x20, 0x2f], [0x3a, 0x7e]],
        ),
        (
            &[[0x20, 0x7e]],
            &[[0x20, 0x20], [0x7e, 0x7e]],
            &[[0x21, 0x7d]],
        ),
        (&[[0x20, 0x7e]], &[[0, 0x2f], [0x70, 0xff]], &[[0x30, 0x6f]]),
        // A range can cut into several ones.
        (
            &[[0x20, 0x7e], [0xa0, 0xff]],
            &[[0x70, 0xaf]],
            &[[0x20, 0x6f], [0xb0, 0xff]],
        ),
        (
            &[[0x20, 0x2f], [0x40, 0x4f], [0x60, 0x6f]],
            &[[0x28, 0x68]],
            &[[0x20, 0x27], [0x69, 0x6f]],
        ),
        (
            &[[0, u32::MAX]],
            &[[0, 0], [0x20, 0x7e], [u32::MAX, u32::MAX]],
            &[[1, 0x1f], [0x7f, u32::MAX - 1]],
        ),
    ];
    let context = Context::default();
    for (ranges, other, expected) in cases {
        let mut builder = Builder::new(&context);
        builder.add(ranges);
        builder.subtract(other);
        assert_eq!(Vec::from(builder), expected);
    }
}

#[test]
fn subtract_text() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    builder.add(&[[0x20, 0x7e], [0x1f600, 0x1f600]]);
    builder.subtract_text("");
    assert_eq!(
        Vec::from(builder.clone()),
        [[0x20, 0x7e], [0x1f600, 0x1f600]]
    );
    // The codepoints are taken as they are, in any order and with repetitions.
    builder.subtract_text("cabbage 😀");
    assert_eq!(
        Vec::from(builder.clone()),
        [[0x21, 0x60], [0x64, 0x64], [0x66, 0x66], [0x68, 0x7e]]
    );
    // What is not there is ignored.
    builder.subtract_text("Ä");
    assert_eq!(
        Vec::from(builder),
        [[0x21, 0x60], [0x64, 0x64], [0x66, 0x66], [0x68, 0x7e]]
    );
}

#[test]
fn subtract_unsorted() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    builder.add(&[[0x20, 0x7e], [0xa0, 0xff]]);
    // A range whose first codepoint is above the last one is ignored.
    builder.subtract(&[[0x70, 0xaf], [0x7e, 0x20], [0x30, 0x39], [0x35, 0x40]]);
    assert_eq!(
        Vec::from(builder),
        [[0x20, 0x2f], [0x41, 0x6f], [0xb0, 0xff]]
    );
}
