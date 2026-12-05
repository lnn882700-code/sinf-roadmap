#[allow(unused_macros)]
macro_rules! serialize_struct {
    ($serializer:expr, $name:literal, $len:expr, $($field:literal => $value:expr),+ $(,)?) => {{
        use serde::ser::SerializeStruct as _;
        let mut state = $serializer.serialize_struct($name, $len)?;
        $(state.serialize_field($field, &$value)?;)+
        state.end()
    }};
}

#[cfg(feature = "component")]
mod component;
#[cfg(feature = "disk")]
mod disk;
mod error;
#[cfg(feature = "gpu")]
mod gpu;
#[cfg(feature = "network")]
mod network;
#[cfg(feature = "system")]
mod system;
#[cfg(test)]
mod tests;
#[cfg(feature = "user")]
mod user;

#[allow(unused_imports)]
use serde::{Serialize, Serializer};

#[cfg(any(feature = "user", feature = "system"))]
impl Serialize for crate::Gid {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_newtype_struct("Gid", &self.to_string())
    }
}

#[cfg(any(feature = "user", feature = "system"))]
impl Serialize for crate::Uid {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_newtype_struct("Uid", &self.to_string())
    }
}
