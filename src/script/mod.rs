#[cfg(test)]
mod tests;

use crate::builder::intersect;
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

    /// Partition the codepoints by script.
    ///
    /// Each script is given by its ISO 15924 code, as in `Latn`, along with the codepoints that
    /// it has. The scripts are sorted by code, and those without any of the codepoints are left
    /// out. A codepoint belongs to one script only, and none is left out, since those that are
    /// common to scripts, inherited, and unknown belong to `Zyyy`, `Zinh`, and `Zzzz`,
    /// respectively. The ranges of a script are sorted and neither overlap nor touch each other.
    pub fn partition_by_script(&self) -> Vec<(&'static str, Vec<[u32; 2]>)> {
        let mut scripts = self
            .context()
            .scripts
            .values()
            .map(|(code, ranges)| (*code, intersect(self.ranges(), ranges)))
            .filter(|(_, ranges)| !ranges.is_empty())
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
