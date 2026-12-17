use std::fmt::{Display, Formatter};

/// An error.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Error(pub(crate) String);

/// A result.
pub type Result<T> = std::result::Result<T, Error>;

macro_rules! raise(
    ($($argument:tt)*) => (return Err($crate::Error(format!($($argument)*))));
);

pub(crate) use raise;

impl Display for Error {
    #[inline]
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for Error {}
