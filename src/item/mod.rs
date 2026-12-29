#[cfg(test)]
mod tests;

use std::str::FromStr;

use crate::error::raise;
use crate::{Error, Result};

const LANGUAGE_PREFIX: &str = "language:";
const SCRIPT_PREFIX: &str = "script:";

/// An item.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Item {
    /// Whether the codepoints are removed instead of being added.
    pub negated: bool,
    /// The codepoints.
    pub set: Set,
}

/// A set of codepoints.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Set {
    /// A range.
    Range([u32; 2]),
    /// A language given by its BCP 47 tag.
    Language(String),
    /// A script given by its ISO 15924 code.
    Script(String),
    /// A language or, failing that, a script.
    Named(String),
}

impl From<[u32; 2]> for Item {
    /// Create an item that adds a range.
    #[inline]
    fn from(range: [u32; 2]) -> Self {
        Self {
            negated: false,
            set: Set::Range(range),
        }
    }
}

impl FromStr for Item {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        let (negated, rest) = match value.strip_prefix('!') {
            Some(rest) => (true, rest),
            _ => (false, value),
        };
        let set = if let Some(name) = rest.strip_prefix(LANGUAGE_PREFIX) {
            Set::Language(parse_name(name, value)?)
        } else if let Some(name) = rest.strip_prefix(SCRIPT_PREFIX) {
            Set::Script(parse_name(name, value)?)
        } else if let Some(start) = parse_codepoint(rest) {
            Set::Range([start, start])
        } else if let Some((start, end)) = rest.split_once('-')
            && let Some(start) = parse_codepoint(start)
            && let Some(end) = parse_codepoint(end)
        {
            if start > end {
                raise!("found a malformed range in {value}");
            }
            Set::Range([start, end])
        } else {
            Set::Named(parse_name(rest, value)?)
        };
        Ok(Self { negated, set })
    }
}

fn parse_codepoint(value: &str) -> Option<u32> {
    if value.is_empty() || value.len() > 6 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(value, 16)
        .ok()
        .filter(|value| *value <= 0x10ffff)
}

// A name is made of letters and digits in parts separated by hyphens.
fn parse_name(name: &str, value: &str) -> Result<String> {
    if !name
        .split('-')
        .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_alphanumeric()))
    {
        raise!("found a malformed item {value}");
    }
    Ok(name.into())
}
