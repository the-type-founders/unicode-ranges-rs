use crate::{Item, Set};

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
fn parse_success() {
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

#[test]
fn parse_failure() {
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
