#[cfg(feature = "network")]
pub(crate) mod network;
#[cfg(feature = "system")]
mod smbios;

#[cfg(feature = "system")]
pub(crate) use self::smbios::*;
