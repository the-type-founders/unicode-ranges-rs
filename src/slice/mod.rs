use crate::builder::normalize;
use crate::error::raise;
use crate::{Builder, Context, Result};

// A language with slices.
#[derive(Clone, Debug)]
pub(crate) struct Language {
    // The BCP 47 tag as it is written.
    pub(crate) code: &'static str,
    // The ISO 15924 codes of the scripts that the language is written in.
    pub(crate) scripts: &'static [&'static str],
    // The codepoints of all the slices.
    pub(crate) ranges: Vec<[u32; 2]>,
    // The slices sorted by priority.
    pub(crate) slices: &'static [&'static [[u32; 2]]],
}

impl Context {
    // Return a language with slices given by its BCP 47 tag if any.
    pub(crate) fn slices(&self, name: &str) -> Option<&Language> {
        self.slices.get(&name.to_ascii_lowercase())
    }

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
                        slices,
                    };
                    (language.code.to_ascii_lowercase(), language)
                }),
        );
        self
    }
}

// Slice codepoints given in the order of their priority into ones that have as many codepoints
// as one another, give or take one. The number of slices is the smallest one that leaves none
// with more codepoints than the size unless it is above the limit, in which case it is the limit.
pub(crate) fn slice<'l>(
    context: &'l Context,
    codepoints: &[u32],
    size: usize,
    limit: usize,
) -> Result<Vec<Builder<'l>>> {
    if size == 0 {
        raise!("found a size of zero");
    }
    if limit == 0 {
        raise!("found a limit of zero");
    }
    let count = codepoints.len().div_ceil(size).min(limit);
    let mut slices = Vec::with_capacity(count);
    let mut rest = codepoints;
    for index in 0..count {
        // The first ones take what is left over.
        let size = codepoints.len() / count + usize::from(index < codepoints.len() % count);
        let (slice, other) = rest.split_at(size);
        rest = other;
        let mut ranges = slice.iter().map(|value| [*value, *value]).collect();
        normalize(&mut ranges);
        slices.push(Builder::with_ranges(context, ranges));
    }
    Ok(slices)
}
