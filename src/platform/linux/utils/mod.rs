#[cfg(any(feature = "disk", feature = "system"))]
mod fs;
#[cfg(any(feature = "disk", feature = "system"))]
mod parse;

#[cfg(any(feature = "disk", feature = "system"))]
pub(crate) use self::fs::*;
#[cfg(any(feature = "disk", feature = "system"))]
pub(crate) use self::parse::*;
