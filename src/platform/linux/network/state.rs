use crate::InterfaceOperationalState;

impl InterfaceOperationalState {
    pub(crate) fn from_data(data: &[u8]) -> Self {
        // See the /sys/class/net/<iface>/operstate section of the kernel ABI docs.
        match data {
            b"unknown" => Self::Unknown,
            b"notpresent" => Self::NotPresent,
            b"down" => Self::Down,
            b"lowerlayerdown" => Self::LowerLayerDown,
            b"testing" => Self::Testing,
            b"dormant" => Self::Dormant,
            b"up" => Self::Up,
            _ => Self::Other,
        }
    }
}
