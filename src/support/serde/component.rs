use serde::{Serialize, Serializer};

impl Serialize for crate::Components {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(self.iter())
    }
}

impl Serialize for crate::Component {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_struct!(
            serializer,
            "Component",
            5,
            "id" => self.id(),
            "temperature" => self.temperature(),
            "max" => self.max(),
            "critical" => self.critical(),
            "label" => self.label(),
        )
    }
}
