use base64ct::{Base64UrlUnpadded, Encoding};

use super::{PREFIX, decode};
use crate::{Item, Set};

macro_rules! ok(($result:expr) => ($result.unwrap()));

fn pack(data: &[u8]) -> String {
    Base64UrlUnpadded::encode_string(data)
}

fn unpack(items: Vec<Item>) -> Vec<[u32; 2]> {
    items
        .into_iter()
        .map(|item| match item {
            Item {
                negated: false,
                set: Set::Range(range),
            } => range,
            _ => unreachable!(),
        })
        .collect()
}

#[test]
fn decode_failure() {
    let cases: &[&[u8]] = &[
        // A range is cut short.
        &[0x20],
        &[0x20, 0x5e, 0x01],
        &[0x80],
        &[0x20, 0x80],
        // A number is in more bytes than it takes.
        &[0x80, 0x00, 0x00],
        &[0x20, 0x80, 0x00],
        &[0xa0, 0x80, 0x00, 0x00],
        // A number is in more bytes than any takes.
        &[0x80, 0x80, 0x80, 0x01, 0x00],
        // A range goes beyond the last codepoint.
        &[0x80, 0x80, 0x44, 0x00],
        &[0x00, 0x80, 0x80, 0x44],
        &[0xff, 0xff, 0x43, 0x01],
        &[0xff, 0xff, 0x43, 0x00, 0x00, 0x00],
        &[0x00, 0xff, 0xff, 0x43, 0x00, 0x00],
    ];
    for data in cases {
        assert!(decode(&pack(data)).is_err(), "{data:x?}");
    }
    for data in ["IF4=", "IF4 ", "I", "IF+_", "IF/_", "IF5"] {
        assert!(decode(data).is_err(), "{data}");
    }
}

#[test]
fn decode_success() {
    let cases: &[(&[u8], &[[u32; 2]])] = &[
        (&[], &[]),
        (&[0x00, 0x00], &[[0, 0]]),
        (&[0x20, 0x5e], &[[0x20, 0x7e]]),
        (&[0x20, 0x5e, 0x00, 0x00], &[[0x20, 0x7e], [0x80, 0x80]]),
        (&[0x99, 0x40, 0x00], &[[0x2019, 0x2019]]),
        (&[0x00, 0xff, 0xff, 0x43], &[[0, 0x10ffff]]),
        (&[0xff, 0xff, 0x43, 0x00], &[[0x10ffff, 0x10ffff]]),
        (
            &[0x00, 0xfd, 0xff, 0x43, 0x00, 0x00],
            &[[0, 0x10fffd], [0x10ffff, 0x10ffff]],
        ),
    ];
    for (data, ranges) in cases {
        assert_eq!(unpack(ok!(decode(&pack(data)))), *ranges, "{data:x?}");
        assert_eq!(super::encode(ranges), format!("{PREFIX}{}", pack(data)));
    }
}

#[test]
fn encode() {
    assert_eq!(super::encode(&[]), "base64:");
    assert_eq!(super::encode(&[[0x20, 0x7e]]), "base64:IF4");
    // The same codepoints give the same data however they are given.
    for ranges in [
        &[[0x30, 0x7e], [0x20, 0x40]][..],
        &[[0x20, 0x50], [0x51, 0x51], [0x52, 0x7e]],
        &[[0x7e, 0x20], [0x20, 0x7e], [0x20, 0x7e]],
    ] {
        assert_eq!(super::encode(ranges), "base64:IF4", "{ranges:x?}");
    }
    // What lies beyond the last codepoint is ignored.
    assert_eq!(
        super::encode(&[[0x10fffe, 0x110000], [0x110001, u32::MAX]]),
        super::encode(&[[0x10fffe, 0x10ffff]]),
    );
    // What is encoded is decoded as it is.
    let ranges = [[0, 0], [2, 0x7f], [0x4000, 0x1ffff], [0x10ffff, 0x10ffff]];
    let value = super::encode(&ranges);
    let data = ok!(value.strip_prefix(PREFIX));
    assert_eq!(unpack(ok!(decode(data))), ranges);
}

#[test]
fn encode_text() {
    assert_eq!(super::encode_text(""), "base64:");
    let text = (0x20..=0x7e).filter_map(char::from_u32).collect::<String>();
    assert_eq!(super::encode_text(&text), "base64:IF4");
    // The same codepoints give the same data however they are ordered or repeated.
    assert_eq!(
        super::encode_text("cabbage"),
        super::encode(&[[0x61, 0x63], [0x65, 0x65], [0x67, 0x67]]),
    );
    assert_eq!(super::encode_text("cabbage"), super::encode_text("abceg"));
    // A text beyond the Basic Multilingual Plane gives its codepoints and not its surrogates.
    assert_eq!(
        super::encode_text("Ä😀"),
        super::encode(&[[0xc4, 0xc4], [0x1f600, 0x1f600]]),
    );
    // What is encoded is decoded as it is.
    let value = super::encode_text("Hello, world! 😀");
    let data = ok!(value.strip_prefix(PREFIX));
    assert_eq!(
        unpack(ok!(decode(data))),
        [
            [0x20, 0x21],
            [0x2c, 0x2c],
            [0x48, 0x48],
            [0x64, 0x65],
            [0x6c, 0x6c],
            [0x6f, 0x6f],
            [0x72, 0x72],
            [0x77, 0x77],
            [0x1f600, 0x1f600],
        ],
    );
}
