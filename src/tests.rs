use crate::{Item, Set};

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[cfg(feature = "base64")]
#[test]
fn parse_data_failure() {
    // Data are given on their own.
    for value in [
        "base64:IF4,a0",
        "a0,base64:IF4",
        "!base64:IF4",
        "Base64:IF4",
    ] {
        assert!(crate::parse(value).is_err(), "{value}");
    }
}

#[cfg(not(feature = "base64"))]
#[test]
fn parse_data_failure() {
    assert!(crate::parse("base64:IF4").is_err());
}

#[cfg(feature = "base64")]
#[test]
fn parse_data_success() {
    let range = |range| Item {
        negated: false,
        set: Set::Range(range),
    };

    assert_eq!(ok!(crate::parse("base64:")), []);
    assert_eq!(ok!(crate::parse("base64:IF4")), [range([0x20, 0x7e])]);
    assert_eq!(
        ok!(crate::parse("base64:IF4AAA")),
        [range([0x20, 0x7e]), range([0x80, 0x80])],
    );
}

#[test]
fn parse_items_failure() {
    for value in [
        "",
        ",",
        "20-7e,",
        ",20-7e",
        "20-7e,,a0",
        "20-7e, a0",
        "20-7e;a0",
    ] {
        assert!(crate::parse(value).is_err(), "{value}");
    }
}

#[test]
fn parse_items_success() {
    use Set::*;

    assert_eq!(
        ok!(crate::parse("latn,!22-aa,language:de,2019")),
        [
            Item {
                negated: false,
                set: Named("latn".into()),
            },
            Item {
                negated: true,
                set: Range([0x22, 0xaa]),
            },
            Item {
                negated: false,
                set: Language("de".into()),
            },
            Item {
                negated: false,
                set: Range([0x2019, 0x2019]),
            },
        ],
    );
    assert_eq!(ok!(crate::parse("20")).len(), 1);
}
