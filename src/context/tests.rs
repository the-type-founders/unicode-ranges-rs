use super::Context;

macro_rules! ok(($result:expr) => ($result.unwrap()));

fn resolve(value: &str) -> crate::Result<Vec<[u32; 2]>> {
    Context::default()
        .resolve(&crate::parse(value)?)
        .map(Vec::from)
}

#[test]
fn resolve_ranges() {
    let cases: [(&str, &[[u32; 2]]); 13] = [
        ("20-7e", &[[0x20, 0x7e]]),
        ("2019,20", &[[0x20, 0x20], [0x2019, 0x2019]]),
        // The ranges that overlap or touch are merged.
        ("20-7e,30-a0", &[[0x20, 0xa0]]),
        ("20-7e,7f,80-ff", &[[0x20, 0xff]]),
        ("20-7e,80-ff", &[[0x20, 0x7e], [0x80, 0xff]]),
        ("0-10ffff,20", &[[0, 0x10ffff]]),
        // The items are applied in their order.
        ("20-7e,!30-39", &[[0x20, 0x2f], [0x3a, 0x7e]]),
        ("20-7e,!20,!7e", &[[0x21, 0x7d]]),
        ("20-7e,!41,41", &[[0x20, 0x7e]]),
        ("20-7e,a0-ff,!70-af", &[[0x20, 0x6f], [0xb0, 0xff]]),
        ("20-7e,!0-10ffff", &[]),
        ("!20", &[]),
        // Whatever reads as a codepoint is one.
        ("de", &[[0xde, 0xde]]),
    ];
    for (value, expected) in cases {
        assert_eq!(ok!(resolve(value)), expected, "{value}");
    }

    for value in ["xx", "110000", "20-7e-ff"] {
        assert!(resolve(value).is_err(), "{value}");
    }
}

#[cfg(all(feature = "languages", feature = "scripts"))]
#[test]
fn resolve_languages_and_scripts() {
    // The ranges are sorted and neither overlap nor touch each other.
    for value in ["ja,hani,latn", "zyyy,!ja,20-7e", "hani,!zh,!ja,latn,!en"] {
        let ranges = ok!(resolve(value));
        assert!(!ranges.is_empty());
        assert!(ranges.iter().all(|[start, end]| start <= end));
        assert!(ranges.windows(2).all(|pair| pair[0][1] + 1 < pair[1][0]));
    }
    let count = |value: &str| {
        ok!(resolve(value))
            .iter()
            .map(|[start, end]| end - start + 1)
            .sum::<u32>()
    };
    assert_eq!(count("hani"), 103352);
    assert_eq!(
        count("hani,!ja") + count("ja,!hira,!kana,!zyyy,!zinh"),
        103352
    );
}

#[cfg(not(feature = "languages"))]
#[test]
fn resolve_without_languages() {
    // The items still parse but find nothing.
    for value in ["language:de", "!language:de", "en"] {
        assert!(resolve(value).is_err(), "{value}");
    }
}

#[cfg(not(feature = "scripts"))]
#[test]
fn resolve_without_scripts() {
    // The items still parse but find nothing.
    for value in ["script:latn", "!script:latn", "latn"] {
        assert!(resolve(value).is_err(), "{value}");
    }
}
