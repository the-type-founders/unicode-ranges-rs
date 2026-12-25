#[cfg(test)]
mod tests;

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
