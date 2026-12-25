#[cfg(test)]
mod tests;

#[cfg(feature = "slices")]
use crate::range::intersect;
use crate::{Builder, Context, Result};

impl Builder<'_> {
    /// Add a script given by its ISO 15924 code.
    pub fn add_script(&mut self, name: &str) -> Result<()> {
        let ranges = self.context().script(name)?;
        self.add(ranges);
        Ok(())
    }

    /// Subtract a script given by its ISO 15924 code.
    pub fn subtract_script(&mut self, name: &str) -> Result<()> {
        let ranges = self.context().script(name)?;
        self.subtract(ranges);
        Ok(())
    }
}

#[cfg(feature = "slices")]
impl<'l> Builder<'l> {
    /// Partition the codepoints by script.
    ///
    /// Each script is given by its ISO 15924 code, as in `Latn`, along with the codepoints that
    /// it has. The scripts are sorted by code, and those without any of the codepoints are left
    /// out. A codepoint belongs to one script only, and none is left out, since those that are
    /// common to scripts, inherited, and unknown belong to `Zyyy`, `Zinh`, and `Zzzz`,
    /// respectively.
    pub fn partition_by_script(&self) -> Vec<(&'static str, Builder<'l>)> {
        let context = self.context();
        let mut scripts = context
            .scripts
            .values()
            .map(|(code, ranges)| (*code, intersect(self.ranges(), ranges)))
            .filter(|(_, ranges)| !ranges.is_empty())
            .map(|(code, ranges)| (code, Builder::with_ranges(context, ranges)))
            .collect::<Vec<_>>();
        scripts.sort_unstable_by_key(|(code, _)| *code);
        scripts
    }
}

impl Context {
    // Add all scripts.
    pub(crate) fn with_scripts(mut self) -> Self {
        self.scripts.extend(
            unicode_scripts::Context::default()
                .iter()
                .map(|(script, ranges)| (script.code.to_ascii_lowercase(), (script.code, ranges))),
        );
        self
    }
}
