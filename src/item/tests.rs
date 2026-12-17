use super::{Item, Set};

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
fn parse_success() {
    use Set::*;

    fn add(set: Set) -> Item {
        Item {
            negated: false,
            set,
        }
    }

    fn remove(set: Set) -> Item {
        Item { negated: true, set }
    }

    let cases = [
        ("20", add(Range([0x20, 0x20]))),
        ("20-7e", add(Range([0x20, 0x7e]))),
        ("0-10ffff", add(Range([0, 0x10ffff]))),
        ("0020-007E", add(Range([0x20, 0x7e]))),
        ("20-20", add(Range([0x20, 0x20]))),
        ("!2019", remove(Range([0x2019, 0x2019]))),
        // Whatever reads as a codepoint or a range is one.
        ("de", add(Range([0xde, 0xde]))),
        ("be-fa", add(Range([0xbe, 0xfa]))),
        ("face", add(Range([0xface, 0xface]))),
        ("language:de", add(Language("de".into()))),
        ("script:face", add(Script("face".into()))),
        // Whatever does not is a name.
        ("latn", add(Named("latn".into()))),
        ("Latn", add(Named("Latn".into()))),
        ("sr-Latn", add(Named("sr-Latn".into()))),
        ("110000", add(Named("110000".into()))),
        ("0000020", add(Named("0000020".into()))),
        ("20-7e-ff", add(Named("20-7e-ff".into()))),
        ("language:sr-Latn", add(Language("sr-Latn".into()))),
        ("!script:zyyy", remove(Script("zyyy".into()))),
    ];
    for (value, expected) in cases {
        assert_eq!(ok!(value.parse::<Item>()), expected, "{value}");
    }
}

#[test]
fn parse_failure() {
    for value in [
        "",
        "!",
        "!!20",
        "7e-20",
        "20-",
        "-20",
        "20 -7e",
        " 20",
        "latn-",
        "sr--latn",
        "sr_latn",
        "language:",
        "script:",
        "language:sr:latn",
        "feature:liga",
        "(20)",
        "20,7e",
    ] {
        assert!(value.parse::<Item>().is_err(), "{value}");
    }
}
