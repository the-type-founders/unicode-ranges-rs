use crate::{Builder, Context};

macro_rules! ok(($result:expr) => ($result.unwrap()));

fn resolve(value: &str) -> crate::Result<Vec<[u32; 2]>> {
    Context::default()
        .resolve(&crate::parse(value)?)
        .map(Vec::from)
}

#[test]
fn add_script() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    ok!(builder.add_script("grek"));
    assert_eq!(
        Vec::from(builder.clone())[..2],
        [[0x370, 0x373], [0x375, 0x377]]
    );
    let ranges = Vec::from(builder.clone());
    ok!(builder.add_script("Grek"));
    assert_eq!(Vec::from(builder.clone()), ranges);
    assert!(builder.add_script("el").is_err());
    assert!(builder.add_script("xxxx").is_err());
    assert_eq!(Vec::from(builder), ranges);
}

#[test]
fn subtract_script() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    builder.add(&[[0x20, 0x7e]]);
    ok!(builder.subtract_script("latn"));
    assert_eq!(
        Vec::from(builder.clone()),
        [[0x20, 0x40], [0x5b, 0x60], [0x7b, 0x7e]]
    );
    ok!(builder.add_script("latn"));
    ok!(builder.subtract_script("Latn"));
    assert_eq!(
        Vec::from(builder.clone()),
        [[0x20, 0x40], [0x5b, 0x60], [0x7b, 0x7e]]
    );
    assert!(builder.subtract_script("en").is_err());
}

#[test]
fn resolve_script() {
    assert!(ok!(resolve("latn,!script:Latn")).is_empty());

    // A name is a script if it is not a language.
    assert_eq!(ok!(resolve("grek")), ok!(resolve("script:grek")));
    assert_eq!(ok!(resolve("grek"))[..2], [[0x370, 0x373], [0x375, 0x377]]);
    // The digits, the punctuation, and the space do not come with the script.
    assert_eq!(ok!(resolve("30-39,2e,20,!latn")).len(), 3);

    for value in ["script:en", "script:de", "script:xxxx"] {
        assert!(resolve(value).is_err(), "{value}");
    }
}

#[cfg(feature = "slices")]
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

#[cfg(feature = "slices")]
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
