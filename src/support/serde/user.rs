use serde::{Serialize, Serializer};

impl Serialize for crate::Users {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(self.iter())
    }
}

impl Serialize for crate::User {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_struct!(
            serializer,
            "User",
            4,
            "id" => self.id(),
            "group_id" => self.group_id(),
            "name" => self.name(),
            "groups" => self.groups(),
        )
    }
}

impl Serialize for crate::Group {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_struct!(
            serializer,
            "Group",
            2,
            "id" => self.id(),
            "name" => self.name(),
        )
    }
}
