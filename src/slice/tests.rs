use crate::{Builder, Context};

macro_rules! ok(($result:expr) => ($result.unwrap()));

fn count(ranges: &[[u32; 2]]) -> usize {
    ranges
        .iter()
        .map(|[start, end]| (end - start + 1) as usize)
        .sum()
}

#[test]
fn slice() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    // The private-use codepoint belongs to no slice.
    builder.add_text("日本語のテキスト, ABC\u{e000}");
    assert_eq!(
        ok!(builder.slice("ja")),
        [
            // The syllabaries come first, along with the space.
            vec![
                [0x20, 0x20],
                [0x306e, 0x306e],
                [0x30ad, 0x30ad],
                [0x30b9, 0x30b9],
                [0x30c6, 0x30c6],
                [0x30c8, 0x30c8],
            ],
            // The most common characters come with the Latin letters.
            vec![[0x2c, 0x2c], [0x41, 0x43], [0x65e5, 0x65e5]],
            vec![[0x672c, 0x672c]],
            vec![[0x8a9e, 0x8a9e]],
        ],
    );
    assert_eq!(ok!(builder.slice("JA")), ok!(builder.slice("ja")));
    // The priorities differ from one language to another.
    assert_ne!(ok!(builder.slice("zh")), ok!(builder.slice("ja")));

    for name in ["en", "jpan", "xx"] {
        assert!(builder.slice(name).is_err(), "{name}");
    }
    assert!(ok!(Builder::new(&context).slice("ja")).is_empty());
}

#[test]
fn slice_everything() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    builder.add(&[[0, 0x10ffff]]);
    for (name, total) in [
        ("ja", 16591),
        ("ko", 17493),
        ("zh", 17671),
        ("zh-Hant", 17704),
        ("zh-Hant-HK", 21064),
    ] {
        let slices = ok!(builder.slice(name));
        assert_eq!(slices.len(), 120, "{name}");
        assert_eq!(
            slices.iter().map(|ranges| count(ranges)).sum::<usize>(),
            total
        );
        // The ranges are sorted and neither overlap nor touch each other.
        for ranges in &slices {
            assert!(ranges.iter().all(|[start, end]| start <= end));
            assert!(ranges.windows(2).all(|pair| pair[0][1] + 1 < pair[1][0]));
        }
        // A codepoint belongs to one slice only.
        let mut other = Builder::new(&context);
        for ranges in &slices {
            other.add(ranges);
        }
        assert_eq!(count(&Vec::from(other)), total);
    }
}

#[test]
fn slice_some() {
    let context = Context::default();
    let mut builder = Builder::new(&context);
    builder.add(&[[0x4e00, 0x4eff]]);
    let slices = ok!(builder.slice("ja"));
    assert!(slices.len() > 1);
    assert!(slices.len() < 120);
    let total = slices.iter().map(|ranges| count(ranges)).sum::<usize>();
    assert!(total > 0 && total <= 0x100);
}
