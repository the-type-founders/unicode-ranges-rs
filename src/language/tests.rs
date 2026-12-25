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

#[cfg(feature = "slices")]
#[test]
fn partition_by_language() {
    let context = Context::default();
    let build = |ranges: &[[u32; 2]]| {
        let mut builder = Builder::new(&context);
        builder.add(ranges);
        builder
    };

    // The only language written in the script is taken.
    let builder = build(&[[0xac00, 0xac01]]);
    assert_eq!(
        partition(&builder, "Hang"),
        (Some(("ko", vec![[0xac00, 0xac01]])), vec![]),
    );
    assert_eq!(partition(&builder, "hang"), partition(&builder, "Hang"));
    let builder = build(&[[0x3042, 0x3042]]);
    assert_eq!(
        partition(&builder, "Hira"),
        (Some(("ja", vec![[0x3042, 0x3042]])), vec![]),
    );

    // The language whose tag sorts first is taken when several have as many of the codepoints.
    let builder = build(&[[0x65e5, 0x65e5], [0x672c, 0x672c]]);
    assert_eq!(
        partition(&builder, "Hani"),
        (
            Some(("ja", vec![[0x65e5, 0x65e5], [0x672c, 0x672c]])),
            vec![]
        ),
    );
    // The language having the most of the codepoints is taken otherwise, and what it does not
    // have is the rest, the last one being in no language.
    let builder = build(&[
        [0x4e06, 0x4e06],
        [0x4e13, 0x4e13],
        [0x4e23, 0x4e23],
        [0x4e33, 0x4e33],
    ]);
    assert_eq!(
        partition(&builder, "Hani"),
        (
            Some(("zh", vec![[0x4e06, 0x4e06], [0x4e13, 0x4e13]])),
            vec![[0x4e23, 0x4e23], [0x4e33, 0x4e33]],
        ),
    );

    // There is no language when none has any of the codepoints or is written in the script.
    let builder = build(&[[0x4e33, 0x4e33]]);
    assert_eq!(partition(&builder, "Hani"), (None, vec![[0x4e33, 0x4e33]]));
    let builder = build(&[[0x41, 0x5a]]);
    assert_eq!(partition(&builder, "Latn"), (None, vec![[0x41, 0x5a]]));
    assert_eq!(partition(&builder, "xxxx"), (None, vec![[0x41, 0x5a]]));
    let builder = build(&[[0xac00, 0xac01]]);
    assert_eq!(partition(&builder, "Hira"), (None, vec![[0xac00, 0xac01]]));
    assert_eq!(partition(&build(&[]), "Hani"), (None, vec![]));
}

#[cfg(all(feature = "scripts", feature = "slices"))]
#[test]
fn partition_by_language_everything() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    builder.add(&[[0, 0x10ffff]]);
    let languages = builder
        .partition_by_script()
        .into_iter()
        .filter_map(|(script, builder)| {
            let total = count(&Vec::from(builder.clone()));
            let (language, rest) = builder.partition_by_language(script);
            let (language, builder) = language?;
            let (one, other) = (Vec::from(builder), Vec::from(rest));
            assert_eq!(count(&one) + count(&other), total);
            Some((script, language, count(&one)))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        languages,
        [
            ("Hang", "ko", 11324),
            ("Hani", "zh-Hant-HK", 16116),
            ("Hira", "ja", 90),
            ("Kana", "ja", 298),
        ],
    );
}

#[cfg(feature = "slices")]
#[test]
fn slice_by_language() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    builder.add_text("日本語のテキスト");

    // The syllabaries come first.
    assert_eq!(
        slice(&builder, "ja", 2, 10),
        ["のキ", "ステ", "ト日", "本語"],
    );
    assert_eq!(slice(&builder, "JA", 2, 10), slice(&builder, "ja", 2, 10));
    // The slices have as many codepoints as one another, give or take one.
    assert_eq!(slice(&builder, "ja", 3, 10), ["のキス", "テト日", "本語"]);
    assert_eq!(slice(&builder, "ja", 7, 10), ["のキステ", "ト日本語"]);
    assert_eq!(slice(&builder, "ja", 8, 10), ["のキステト日本語"]);
    assert_eq!(slice(&builder, "ja", 100, 10), ["のキステト日本語"]);
    // The limit comes before the size.
    assert_eq!(slice(&builder, "ja", 2, 3), ["のキス", "テト日", "本語"]);
    assert_eq!(slice(&builder, "ja", 1, 1), ["のキステト日本語"]);
    // The priorities differ from one language to another.
    assert_eq!(
        slice(&builder, "ko", 2, 10),
        ["日本", "の語", "スト", "キテ"]
    );

    // The codepoints that the language does not have come last, in their order.
    builder.add_text("\u{e000}A\u{4e33}");
    assert_eq!(
        slice(&builder, "ja", 3, 10),
        ["のキス", "Aテト", "日本語", "\u{4e33}\u{e000}"],
    );

    for name in ["en", "jpan", "xx"] {
        assert!(builder.slice_by_language(name, 2, 10).is_err(), "{name}");
    }
    assert!(builder.slice_by_language("ja", 0, 10).is_err());
    assert!(builder.slice_by_language("ja", 2, 0).is_err());
    assert!(slice(&Builder::new(&context), "ja", 2, 10).is_empty());
}

#[cfg(feature = "slices")]
#[test]
fn slice_by_language_everything() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    // The syllables of Hangul.
    builder.add(&[[0xac00, 0xd7a3]]);
    let ranges = Vec::from(builder.clone());

    let slices = ok!(builder.slice_by_language("ko", 100, 1000))
        .into_iter()
        .map(Vec::from)
        .collect::<Vec<_>>();
    assert_eq!(slices.len(), 112);
    for ranges in &slices {
        let count = ranges
            .iter()
            .map(|[start, end]| end - start + 1)
            .sum::<u32>();
        assert!(count == 99 || count == 100);
        // The ranges are sorted and neither overlap nor touch each other.
        assert!(ranges.windows(2).all(|pair| pair[0][1] + 1 < pair[1][0]));
    }
    // A codepoint belongs to one slice only, and none is left out.
    let mut other = Builder::new(&context);
    for ranges in &slices {
        other.add(ranges);
    }
    assert_eq!(Vec::from(other), ranges);
    assert_eq!(
        slices
            .iter()
            .flatten()
            .map(|[start, end]| end - start + 1)
            .sum::<u32>(),
        11172,
    );

    assert_eq!(ok!(builder.slice_by_language("ko", 100, 64)).len(), 64);
}

#[cfg(all(feature = "scripts", feature = "slices"))]
fn count(ranges: &[[u32; 2]]) -> usize {
    ranges
        .iter()
        .map(|[start, end]| (end - start + 1) as usize)
        .sum()
}

#[cfg(feature = "slices")]
fn partition(
    builder: &Builder,
    script: &str,
) -> (Option<(&'static str, Vec<[u32; 2]>)>, Vec<[u32; 2]>) {
    let (language, rest) = builder.partition_by_language(script);
    (
        language.map(|(code, builder)| (code, Vec::from(builder))),
        Vec::from(rest),
    )
}

#[cfg(feature = "slices")]
fn slice(builder: &Builder, name: &str, size: usize, limit: usize) -> Vec<String> {
    ok!(builder.slice_by_language(name, size, limit))
        .into_iter()
        .map(|builder| {
            Vec::from(builder)
                .into_iter()
                .flat_map(|[start, end]| start..=end)
                .filter_map(char::from_u32)
                .collect()
        })
        .collect()
}
