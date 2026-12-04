#[allow(unused_imports)]
use serde::{Serialize, Serializer, ser::SerializeStruct, ser::SerializeTupleVariant};

use super::{SerializeField, serialize_struct};

#[cfg(feature = "user")]
impl Serialize for crate::Users {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(self.iter())
    }
}

#[cfg(feature = "user")]
impl Serialize for crate::User {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let fields: Vec<Box<SerializeField<S>>> = vec![
            Box::new(|s| s.serialize_field("id", &self.id())),
            Box::new(|s| s.serialize_field("group_id", &self.group_id())),
            Box::new(|s| s.serialize_field("name", &self.name())),
            Box::new(|s| s.serialize_field("groups", &self.groups())),
        ];
        serialize_struct::<S>("User", serializer, fields)
    }
}

#[cfg(feature = "user")]
impl Serialize for crate::Group {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let fields: Vec<Box<SerializeField<S>>> = vec![
            Box::new(|s| s.serialize_field("id", &self.id())),
            Box::new(|s| s.serialize_field("name", &self.name())),
        ];
        serialize_struct::<S>("Group", serializer, fields)
    }
}
