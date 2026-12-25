use crate::{Builder, Context};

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

#[cfg(feature = "scripts")]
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

#[cfg(feature = "scripts")]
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
