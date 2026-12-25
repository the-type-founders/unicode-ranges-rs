//! Arithmetic on ranges of Unicode codepoints.
//!
//! Codepoints are given as closed ranges, each containing both the first and the last codepoint.
//! A single codepoint is given as a range whose ends coincide.
//!
//! A set of codepoints can be composed of items separated by commas and given in the order of
//! their application:
//!
//! ```text
//! {item},{item},…
//! ```
//!
//! An item adds codepoints or, when it starts with an exclamation mark, removes them. It is one
//! of the following:
//!
//! * a codepoint in hexadecimal, as in `2019`,
//! * a range of codepoints in hexadecimal, as in `20-7e`,
//! * a language given by its BCP 47 tag, as in `language:de`, which stands for what it takes to
//!   write in it: its letters in all cases, its numbers, its punctuation, and whitespace,
//! * a script given by its ISO 15924 code, as in `script:latn`, or
//! * a name without a prefix, as in `latn`, which is a language or, failing that, a script.
//!
//! The languages come with the feature `languages` and the scripts with the feature `scripts`,
//! both of which are enabled by default.
//!
//! Whatever reads as a codepoint or a range is one, even if it is also the name of a language or a
//! script, as in `de`. The prefixes are for telling them apart. The names of languages and scripts
//! are looked up irrespective of the case of letters.
//!
//! ```
//! # #[cfg(all(feature = "languages", feature = "scripts"))]
//! # {
//! let context = unicode_ranges::Context::default();
//! let items = unicode_ranges::parse("language:de,!script:zyyy").unwrap();
//! let ranges: Vec<[u32; 2]> = context.resolve(&items).unwrap().into();
//! let characters: String = ranges
//!     .into_iter()
//!     .flat_map(|[start, end]| start..=end)
//!     .filter_map(char::from_u32)
//!     .collect();
//! assert_eq!(characters, "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyzÄÖÜßäöüẞ");
//! # }
//! ```
//!
//! With the feature `base64`, a set of codepoints can also be given as data, which are its
//! ranges encoded using the alphabet of Base64 for locations without padding:
//!
//! ```text
//! base64:{data}
//! ```
//!
//! Data are given on their own, without any items, and the same codepoints always give the same
//! data, which makes them suitable for telling sets apart:
//!
//! ```
//! # #[cfg(all(feature = "base64", feature = "languages", feature = "scripts"))]
//! # {
//! let context = unicode_ranges::Context::default();
//! let items = unicode_ranges::parse("language:de,!script:zyyy").unwrap();
//! let ranges: Vec<[u32; 2]> = context.resolve(&items).unwrap().into();
//! let data = unicode_ranges::encode(&ranges);
//! assert_eq!(data, "base64:QRkFGUgAEAAEAAEAAwAQAAQAoDsA");
//! let items = unicode_ranges::parse(&data).unwrap();
//! assert_eq!(Vec::from(context.resolve(&items).unwrap()), ranges);
//! # }
//! ```
//!
//! The codepoints of a text can also be encoded directly:
//!
//! ```
//! # #[cfg(feature = "base64")]
//! # {
//! let data = unicode_ranges::encode_text("Hello, world!");
//! assert_eq!(data, "base64:IAEJABoAGgEFAAEAAQADAA");
//! # }
//! ```
//!
//! The codepoints can be partitioned by script and, with the feature `slices`, those of a script
//! by language, which sets apart the ones of a language with a large character set that is
//! written in the script:
//!
//! ```
//! # #[cfg(all(feature = "scripts", feature = "slices"))]
//! # {
//! let context = unicode_ranges::Context::default();
//! let mut builder = unicode_ranges::Builder::new(&context);
//! builder.add_text("日本語のテキスト");
//! let languages: Vec<_> = builder
//!     .partition_by_script()
//!     .into_iter()
//!     .map(|(script, builder)| {
//!         let (language, _) = builder.partition_by_language(script);
//!         (script, language.map(|(language, _)| language))
//!     })
//!     .collect();
//! assert_eq!(
//!     languages,
//!     [("Hani", Some("ja")), ("Hira", Some("ja")), ("Kana", Some("ja"))],
//! );
//! # }
//! ```
//!
//! The codepoints are accumulated in a builder, which can also be used on its own:
//!
//! ```
//! # #[cfg(all(feature = "languages", feature = "scripts"))]
//! # {
//! let context = unicode_ranges::Context::default();
//! let mut builder = unicode_ranges::Builder::new(&context);
//! builder.add_language("de").unwrap();
//! builder.subtract_script("zyyy").unwrap();
//! let ranges: Vec<[u32; 2]> = builder.into();
//! let characters: String = ranges
//!     .into_iter()
//!     .flat_map(|[start, end]| start..=end)
//!     .filter_map(char::from_u32)
//!     .collect();
//! assert_eq!(characters, "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyzÄÖÜßäöüẞ");
//! # }
//! ```

mod builder;
mod context;
#[cfg(feature = "base64")]
mod data;
mod error;
mod item;
#[cfg(feature = "languages")]
mod language;
mod range;
#[cfg(feature = "scripts")]
mod script;
#[cfg(feature = "slices")]
mod slice;

#[cfg(test)]
mod tests;

pub use builder::Builder;
pub use context::Context;
#[cfg(feature = "base64")]
pub use data::{encode, encode_text};
pub use error::{Error, Result};
pub use item::{Item, Set};

/// Parse items separated by commas or, with the feature `base64`, data.
pub fn parse(value: &str) -> Result<Vec<Item>> {
    #[cfg(feature = "base64")]
    if let Some(value) = value.strip_prefix(data::PREFIX) {
        return data::decode(value);
    }
    value.split(',').map(str::parse).collect()
}
