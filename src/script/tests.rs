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
