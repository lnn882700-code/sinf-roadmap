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
use serde::{Serialize, Serializer, ser::SerializeStruct, ser::SerializeTupleVariant};

#[allow(dead_code)]
#[rustfmt::skip]
type SerializeField<'a, S> = dyn FnOnce(
    &mut <S as Serializer>::SerializeStruct
) -> Result<(), <S as Serializer>::Error> + 'a;

#[allow(dead_code)]
fn serialize_struct<'a, S: Serializer>(
    struct_name: &'static str,
    serializer: S,
    fields: Vec<Box<SerializeField<'a, S>>>,
) -> Result<S::Ok, S::Error> {
    let mut state = serializer.serialize_struct(struct_name, fields.len())?;

    for call in fields {
        call(&mut state)?;
    }

    state.end()
}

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
