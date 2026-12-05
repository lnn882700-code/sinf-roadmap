use serde::{Serialize, Serializer};

impl Serialize for crate::Disk {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_struct!(
            serializer,
            "Disk",
            10,
            "kind" => self.kind(),
            "id" => self.id(),
            "name" => self.name().to_string_lossy(),
            "file_system" => self.file_system().to_string_lossy(),
            "mount_point" => self.mount_point().to_string_lossy(),
            "total_space" => self.total_space(),
            "available_space" => self.available_space(),
            "is_removable" => self.is_removable(),
            "is_read_only" => self.is_read_only(),
            "usage" => self.usage(),
        )
    }
}

impl Serialize for crate::Disks {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(self.iter())
    }
}

impl Serialize for crate::DiskKind {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let (index, variant, maybe_value) = match *self {
            Self::HDD => (0, "HDD", None),
            Self::SSD => (1, "SSD", None),
            Self::External => (2, "External", None),
            Self::Network => (3, "Network", None),
            Self::DiskImage => (4, "DiskImage", None),
            Self::Unknown(ref s) => (5, "Unknown", Some(s)),
        };

        if let Some(ref value) = maybe_value {
            serializer.serialize_newtype_variant("DiskKind", index, variant, value)
        } else {
            serializer.serialize_unit_variant("DiskKind", index, variant)
        }
    }
}
