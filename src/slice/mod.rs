use crate::Context;
use crate::builder::normalize;

// A language with slices.
#[derive(Clone, Debug)]
pub(crate) struct Language {
    // The BCP 47 tag as it is written.
    pub(crate) code: &'static str,
    // The ISO 15924 codes of the scripts that the language is written in.
    pub(crate) scripts: &'static [&'static str],
    // The codepoints of all the slices.
    pub(crate) ranges: Vec<[u32; 2]>,
}

impl Context {
    // Add all slices.
    pub(crate) fn with_slices(mut self) -> Self {
        self.slices.extend(
            unicode_slices::Context::default()
                .iter()
                .map(|(language, slices)| {
                    let mut ranges = slices.concat();
                    normalize(&mut ranges);
                    let language = Language {
                        code: language.code,
                        scripts: language.scripts,
                        ranges,
                    };
                    (language.code.to_ascii_lowercase(), language)
                }),
        );
        self
    }
}
