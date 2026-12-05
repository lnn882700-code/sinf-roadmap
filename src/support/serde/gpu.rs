use serde::{Serialize, Serializer};

impl Serialize for crate::Gpus {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(self.iter())
    }
}

impl Serialize for crate::Gpu {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_struct!(
            serializer,
            "Gpu",
            6,
            "pci" => self.pci(),
            "vendor" => self.vendor(),
            "model" => self.model(),
            "usage" => self.usage(),
            "total_memory" => self.total_memory(),
            "used_memory" => self.used_memory(),
        )
    }
}
