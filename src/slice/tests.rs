use crate::{Builder, Context};

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
fn partition_by_script() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    // The last one is for private use, and hence its script is unknown.
    builder.add_text("Hello, мир! 日本語のテキスト\u{301}\u{e000}");
    let scripts = builder
        .partition_by_script()
        .into_iter()
        .map(|(code, builder)| (code, Vec::from(builder)))
        .collect::<Vec<_>>();
    assert_eq!(
        scripts,
        [
            ("Cyrl", vec![[0x438, 0x438], [0x43c, 0x43c], [0x440, 0x440]]),
            (
                "Hani",
                vec![[0x65e5, 0x65e5], [0x672c, 0x672c], [0x8a9e, 0x8a9e]]
            ),
            ("Hira", vec![[0x306e, 0x306e]]),
            (
                "Kana",
                vec![
                    [0x30ad, 0x30ad],
                    [0x30b9, 0x30b9],
                    [0x30c6, 0x30c6],
                    [0x30c8, 0x30c8],
                ],
            ),
            (
                "Latn",
                vec![[0x48, 0x48], [0x65, 0x65], [0x6c, 0x6c], [0x6f, 0x6f]],
            ),
            ("Zinh", vec![[0x301, 0x301]]),
            ("Zyyy", vec![[0x20, 0x21], [0x2c, 0x2c]]),
            ("Zzzz", vec![[0xe000, 0xe000]]),
        ],
    );
    assert!(Builder::new(&context).partition_by_script().is_empty());
}

#[test]
fn partition_by_script_everything() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    builder.add(&[[0, 0x10ffff]]);
    let scripts = builder
        .partition_by_script()
        .into_iter()
        .map(|(code, builder)| (code, Vec::from(builder)))
        .collect::<Vec<_>>();
    assert!(scripts.windows(2).all(|pair| pair[0].0 < pair[1].0));
    for (name, ranges) in &scripts {
        assert_eq!(ranges, ok!(context.script(name)), "{name}");
        assert!(ranges.windows(2).all(|pair| pair[0][1] + 1 < pair[1][0]));
    }
    // A codepoint belongs to one script only, and none is left out.
    let count = scripts
        .iter()
        .flat_map(|(_, ranges)| ranges)
        .map(|[start, end]| end - start + 1)
        .sum::<u32>();
    assert_eq!(count, 0x110000);
    let mut other = Builder::new(&context);
    for (_, ranges) in &scripts {
        other.add(ranges);
    }
    assert_eq!(Vec::from(other), [[0, 0x10ffff]]);
}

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

#[test]
fn slice_by_language() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    builder.add_text("日本語のテキスト");
    let slice = |builder: &Builder, name: &str, size: usize, limit: usize| {
        text(ok!(builder.slice_by_language(name, size, limit)))
    };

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

    // The limit is divided between the codepoints that the language has and the rest.
    let mut other = Builder::new(&context);
    other.add_text("日本語\u{4e33}\u{4e4a}");
    assert_eq!(
        slice(&other, "ja", 1, 10),
        ["日", "本", "語", "\u{4e33}", "\u{4e4a}"],
    );
    assert_eq!(
        slice(&other, "ja", 1, 3),
        ["日本", "語", "\u{4e33}\u{4e4a}"],
    );
    assert_eq!(slice(&other, "ja", 1, 2), ["日本語", "\u{4e33}\u{4e4a}"]);
    assert_eq!(slice(&other, "ja", 1, 1), ["\u{4e33}\u{4e4a}日本語"]);
    // The limit is for the rest alone when the language has none of the codepoints.
    let mut other = Builder::new(&context);
    other.add_text("\u{4e33}\u{4e4a}");
    assert_eq!(slice(&other, "ja", 1, 10), ["\u{4e33}", "\u{4e4a}"]);
    assert_eq!(slice(&other, "ja", 1, 1), ["\u{4e33}\u{4e4a}"]);

    for name in ["en", "jpan", "xx"] {
        assert!(builder.slice_by_language(name, 2, 10).is_err(), "{name}");
    }
    assert!(builder.slice_by_language("ja", 0, 10).is_err());
    assert!(builder.slice_by_language("ja", 2, 0).is_err());
    assert!(slice(&Builder::new(&context), "ja", 2, 10).is_empty());
}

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

#[test]
fn slice_by_codepoint() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    builder.add(&[[0x30, 0x39], [0x41, 0x46]]);
    let slice = |size: usize, limit: usize| {
        ok!(builder.slice_by_codepoint(size, limit))
            .into_iter()
            .map(Vec::from)
            .collect::<Vec<_>>()
    };

    // The slices have as many codepoints as one another, give or take one.
    assert_eq!(
        slice(6, 10),
        [
            vec![[0x30, 0x35]],
            vec![[0x36, 0x39], [0x41, 0x41]],
            vec![[0x42, 0x46]],
        ],
    );
    assert_eq!(
        slice(8, 10),
        [vec![[0x30, 0x37]], vec![[0x38, 0x39], [0x41, 0x46]]],
    );
    assert_eq!(slice(16, 10), [vec![[0x30, 0x39], [0x41, 0x46]]]);
    assert_eq!(slice(100, 10), [vec![[0x30, 0x39], [0x41, 0x46]]]);
    assert_eq!(slice(1, 100).len(), 16);
    // The limit comes before the size.
    assert_eq!(slice(1, 2), slice(8, 10));
    assert_eq!(slice(6, 1), slice(16, 10));

    assert!(builder.slice_by_codepoint(0, 10).is_err());
    assert!(builder.slice_by_codepoint(6, 0).is_err());
    assert!(ok!(Builder::new(&context).slice_by_codepoint(6, 10)).is_empty());
}

#[test]
fn slice_by_codepoint_everything() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    builder.add(&[[0, 0x10ffff]]);
    let slices = ok!(builder.slice_by_codepoint(0x10000, 100))
        .into_iter()
        .map(Vec::from)
        .collect::<Vec<_>>();
    // A codepoint belongs to one slice only, and none is left out.
    assert_eq!(slices.len(), 17);
    for (index, ranges) in slices.iter().enumerate() {
        let start = index as u32 * 0x10000;
        assert_eq!(ranges, &[[start, start + 0xffff]]);
    }
}

#[test]
fn slice() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    builder.add_text("Hello, мир! 日本語のテキスト");
    // The slices come script by script.
    assert_eq!(
        text(ok!(builder.slice(2, 10))),
        [
            "им", "р", "日本", "語", "の", "キス", "テト", "He", "lo", " !", ",",
        ],
    );
    // The limit is for a script.
    assert_eq!(
        text(ok!(builder.slice(1, 2))),
        text(ok!(builder.slice(2, 10))),
    );
    assert_eq!(
        text(ok!(builder.slice(2, 1))),
        ["имр", "日本語", "の", "キステト", "Helo", " !,"],
    );

    // The codepoints of the language of a script come before the rest of the script, which no
    // language has here.
    let mut builder = Builder::new(&context);
    builder.add_text("日本語\u{4e33}\u{4e4a}");
    assert_eq!(
        text(ok!(builder.slice(1, 10))),
        ["日", "本", "語", "\u{4e33}", "\u{4e4a}"],
    );
    // The limit is divided between the two.
    assert_eq!(
        text(ok!(builder.slice(1, 3))),
        ["日本", "語", "\u{4e33}\u{4e4a}"],
    );
    assert_eq!(
        text(ok!(builder.slice(1, 2))),
        ["日本語", "\u{4e33}\u{4e4a}"]
    );
    assert_eq!(text(ok!(builder.slice(1, 1))), ["\u{4e33}\u{4e4a}日本語"]);

    assert!(builder.slice(0, 10).is_err());
    assert!(builder.slice(2, 0).is_err());
    assert!(Builder::new(&context).slice(0, 10).is_err());
    assert!(ok!(Builder::new(&context).slice(2, 10)).is_empty());
}

#[test]
fn slice_everything() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    builder.add(&[[0, 0x10ffff]]);
    let slices = ok!(builder.slice(100, 20))
        .into_iter()
        .map(Vec::from)
        .collect::<Vec<_>>();
    assert_eq!(slices.len(), 469);
    // A codepoint belongs to one slice only, and none is left out.
    assert_eq!(
        slices.iter().map(|ranges| count(ranges)).sum::<usize>(),
        0x110000
    );
    let mut other = Builder::new(&context);
    for ranges in &slices {
        other.add(ranges);
    }
    assert_eq!(Vec::from(other), [[0, 0x10ffff]]);

    // A script has no more slices than the limit.
    for (script, builder) in builder.partition_by_script() {
        let slices = ok!(builder.slice(100, 20));
        assert!(!slices.is_empty() && slices.len() <= 20, "{script}");
    }
    // The limit is divided between the language of a script and the rest of the script.
    let scripts = builder.partition_by_script();
    let (_, builder) = ok!(scripts.into_iter().find(|(script, _)| *script == "Hani"));
    let sizes = ok!(builder.slice(100, 20))
        .into_iter()
        .map(|builder| count(&Vec::from(builder)))
        .collect::<Vec<_>>();
    // The language has 16116 of the 103352 codepoints, which is for three of the twenty slices.
    assert_eq!(sizes[..3], [5372; 3]);
    assert_eq!(sizes[3..12], [5132; 9]);
    assert_eq!(sizes[12..], [5131; 8]);
}

fn count(ranges: &[[u32; 2]]) -> usize {
    ranges
        .iter()
        .map(|[start, end]| (end - start + 1) as usize)
        .sum()
}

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

// Give the characters of slices.
fn text(slices: Vec<Builder>) -> Vec<String> {
    slices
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
