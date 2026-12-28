use crate::{Builder, Context};

macro_rules! ok(($result:expr) => ($result.unwrap()));

fn resolve(value: &str) -> crate::Result<Vec<[u32; 2]>> {
    Context::default()
        .resolve(&crate::parse(value)?)
        .map(Vec::from)
}

#[test]
fn add_language() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    ok!(builder.add_language("en"));
    // The letters come in all cases along with the numbers, the punctuation, and whitespace.
    let mut other = builder.clone();
    other.subtract(&[[0x100, 0x10ffff]]);
    assert_eq!(
        Vec::from(other),
        [
            [0x09, 0x0d],
            [0x20, 0x23],
            [0x25, 0x3b],
            [0x3f, 0x5b],
            [0x5d, 0x5d],
            [0x61, 0x7a],
            [0x85, 0x85],
            [0xa7, 0xa7],
        ],
    );
    // The name is looked up irrespective of the case of letters.
    ok!(builder.add_language("DE"));
    let mut other = builder.clone();
    other.subtract(&[[0x100, 0x10ffff]]);
    assert_eq!(
        Vec::from(other),
        [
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
        ],
    );
    ok!(builder.add_language("sr-Latn"));
    // A failure leaves the ranges as they are.
    let ranges = Vec::from(builder.clone());
    assert!(builder.add_language("latn").is_err());
    assert!(builder.add_language("xx").is_err());
    assert_eq!(Vec::from(builder), ranges);
}

#[test]
fn subtract_language() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    builder.add(&[[0x20, 0xff]]);
    ok!(builder.subtract_language("de"));
    assert_eq!(
        Vec::from(builder.clone()),
        [
            [0x24, 0x24],
            [0x3c, 0x3e],
            [0x5c, 0x5c],
            [0x5e, 0x60],
            [0x7c, 0x7c],
            [0x7e, 0x84],
            [0x86, 0xa6],
            [0xa8, 0xaa],
            [0xac, 0xba],
            [0xbc, 0xc3],
            [0xc5, 0xd5],
            [0xd7, 0xdb],
            [0xdd, 0xde],
            [0xe0, 0xe3],
            [0xe5, 0xf5],
            [0xf7, 0xfb],
            [0xfd, 0xff],
        ],
    );
    let ranges = Vec::from(builder.clone());
    assert!(builder.subtract_language("latn").is_err());
    assert_eq!(Vec::from(builder), ranges);
}

#[test]
fn resolve_language() {
    assert_eq!(
        ok!(resolve("language:de")),
        [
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
    );
    assert_eq!(
        ok!(resolve("language:EN,!100-10ffff")),
        [
            [0x09, 0x0d],
            [0x20, 0x23],
            [0x25, 0x3b],
            [0x3f, 0x5b],
            [0x5d, 0x5d],
            [0x61, 0x7a],
            [0x85, 0x85],
            [0xa7, 0xa7],
        ],
    );
    assert!(ok!(resolve("en,!language:en")).is_empty());

    // A name is a language.
    assert_eq!(ok!(resolve("sr-Latn")), ok!(resolve("language:sr-latn")));
    // The digits, the punctuation, and the space come with the language.
    assert!(ok!(resolve("30-39,2e,20,!en")).is_empty());

    for value in ["language:latn", "language:xx"] {
        assert!(resolve(value).is_err(), "{value}");
    }
}

#[test]
fn resolve_language_english() {
    let characters = ok!(resolve("language:en"))
        .into_iter()
        .flat_map(|[start, end]| start..=end)
        .filter_map(char::from_u32)
        .collect::<Vec<_>>();
    #[rustfmt::skip]
    let expected = [
        '\u{9}', // Character tabulation
        '\u{a}', // Line feed
        '\u{b}', // Line tabulation
        '\u{c}', // Form feed
        '\u{d}', // Carriage return
        ' ',
        '!', '"', '#', '%', '&', '\'', '(', ')', '*', '+', ',', '-', '.', '/',
        '0', '1', '2', '3', '4', '5', '6', '7', '8', '9',
        ':', ';', '?', '@',
        'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M',
        'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
        '[', ']',
        'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm',
        'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z',
        '\u{85}', // Next line
        '§',
        '\u{200e}', // Left-to-right mark
        '\u{200f}', // Right-to-left mark
        '‐', '‑',
        '–', '—',
        '‘', '’', '“', '”',
        '†', '‡',
        '…',
        '\u{2028}', // Line separator
        '\u{2029}', // Paragraph separator
        '‰',
        '′', '″',
        '−',
    ];
    assert_eq!(characters, expected);
}
