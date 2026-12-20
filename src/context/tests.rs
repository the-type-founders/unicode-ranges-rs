#[cfg(all(feature = "languages", feature = "scripts"))]
use super::Context;

#[cfg(all(feature = "languages", feature = "scripts"))]
macro_rules! ok(($result:expr) => ($result.unwrap()));

#[cfg(all(feature = "languages", feature = "scripts"))]
#[test]
fn resolve() {
    let context = Context::default();
    let get = |value: &str| context.resolve(&ok!(crate::parse(value))).map(Vec::from);

    let cases: [(&str, &[[u32; 2]]); 17] = [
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
        (
            "language:de",
            &[
                [0x09, 0x0d],
                [0x20, 0x23],
                [0x25, 0x3b],
                [0x3f, 0x5b],
                [0x5d, 0x5d],
                [0x61, 0x7b],
                [0x7d, 0x7d],
                [0x85, 0x85],
                [0xa7, 0xa7],
                [0xab, 0xab],
                [0xbb, 0xbb],
                [0xc4, 0xc4],
                [0xd6, 0xd6],
                [0xdc, 0xdc],
                [0xdf, 0xdf],
                [0xe4, 0xe4],
                [0xf6, 0xf6],
                [0xfc, 0xfc],
                [0x1e9e, 0x1e9e],
                [0x200e, 0x2011],
                [0x2013, 0x2014],
                [0x2018, 0x2018],
                [0x201a, 0x201a],
                [0x201c, 0x201c],
                [0x201e, 0x201e],
                [0x2026, 0x2026],
                [0x2028, 0x2029],
                [0x2030, 0x2030],
                [0x2212, 0x2212],
            ],
        ),
        (
            "language:EN,!100-10ffff",
            &[
                [0x09, 0x0d],
                [0x20, 0x23],
                [0x25, 0x3b],
                [0x3f, 0x5b],
                [0x5d, 0x5d],
                [0x61, 0x7a],
                [0x85, 0x85],
                [0xa7, 0xa7],
            ],
        ),
        ("en,!language:en", &[]),
        ("latn,!script:Latn", &[]),
    ];
    for (value, expected) in cases {
        assert_eq!(ok!(get(value)), expected, "{value}");
    }

    // A name is a language or, failing that, a script.
    assert_eq!(ok!(get("sr-Latn")), ok!(get("language:sr-latn")));
    assert_eq!(ok!(get("grek")), ok!(get("script:grek")));
    assert_eq!(ok!(get("grek"))[..2], [[0x370, 0x373], [0x375, 0x377]]);
    // The digits, the punctuation, and the space come with the language but not the script.
    assert!(ok!(get("30-39,2e,20,!en")).is_empty());
    assert_eq!(ok!(get("30-39,2e,20,!latn")).len(), 3);

    for value in [
        "xx",
        "language:latn",
        "script:en",
        "script:de",
        "110000",
        "20-7e-ff",
    ] {
        assert!(get(value).is_err(), "{value}");
    }

    // The ranges are sorted and neither overlap nor touch each other.
    for value in ["ja,hani,latn", "zyyy,!ja,20-7e", "hani,!zh,!ja,latn,!en"] {
        let ranges = ok!(get(value));
        assert!(!ranges.is_empty());
        assert!(ranges.iter().all(|[start, end]| start <= end));
        assert!(ranges.windows(2).all(|pair| pair[0][1] + 1 < pair[1][0]));
    }
    let count = |value: &str| {
        ok!(get(value))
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
