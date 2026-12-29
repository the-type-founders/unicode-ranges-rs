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
//! Data are given on their own, without any items:
//!
//! ```
//! # #[cfg(feature = "base64")]
//! # {
//! let context = unicode_ranges::Context::default();
//! let items = unicode_ranges::parse("base64:IF4AAA").unwrap();
//! let ranges: Vec<[u32; 2]> = context.resolve(&items).unwrap().into();
//! assert_eq!(ranges, [[0x20, 0x7e], [0x80, 0x80]]);
//! # }
//! ```
//!
//! Ranges can be encoded as data and decoded back directly, without any context. The same
//! codepoints always give the same data, which makes them suitable for telling sets apart:
//!
//! ```
//! # #[cfg(all(feature = "base64", feature = "languages", feature = "scripts"))]
//! # {
//! let context = unicode_ranges::Context::default();
//! let items = unicode_ranges::parse("language:de,!script:zyyy").unwrap();
//! let ranges: Vec<[u32; 2]> = context.resolve(&items).unwrap().into();
//! let data = unicode_ranges::encode(&ranges);
//! assert_eq!(data, "base64:QRkFGUgAEAAEAAEAAwAQAAQAoDsA");
//! assert_eq!(unicode_ranges::decode(&data).unwrap(), ranges);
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
//! With the feature `slices`, the codepoints can be sliced, which gives those that are likely to
//! be needed together. Those of a language with a large character set are sliced by what a text
//! in the language is most likely to need, and the rest by their order. A slice has no more
//! codepoints than a given size unless a script would have more slices than a given limit:
//!
//! ```
//! # #[cfg(feature = "slices")]
//! # {
//! let context = unicode_ranges::Context::default();
//! let mut builder = unicode_ranges::Builder::new(&context);
//! builder.add_text("日本語のテキスト");
//! let slices: Vec<String> = builder
//!     .slice(2, 10)
//!     .unwrap()
//!     .into_iter()
//!     .map(|builder| {
//!         Vec::from(builder)
//!             .into_iter()
//!             .flat_map(|[start, end]| start..=end)
//!             .filter_map(char::from_u32)
//!             .collect()
//!     })
//!     .collect();
//! assert_eq!(slices, ["日本", "語", "の", "キス", "テト"]);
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
pub use data::{decode, encode, encode_text};
pub use error::{Error, Result};
pub use item::{Item, Set};

/// Parse items separated by commas or, with the feature `base64`, data.
pub fn parse(value: &str) -> Result<Vec<Item>> {
    #[cfg(feature = "base64")]
    if value.starts_with(data::PREFIX) {
        let ranges = data::decode(value)?.into_iter();
        return Ok(ranges.map(Item::from).collect());
    }
    value.split(',').map(str::parse).collect()
}
