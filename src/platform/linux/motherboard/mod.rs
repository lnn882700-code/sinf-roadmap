mod device_tree;
mod dmi;

use crate::Error;

pub(crate) struct MotherboardInner;

impl MotherboardInner {
    pub(crate) fn new() -> Result<Self, Error> {
        Ok(Self)
    }

    pub(crate) fn asset_tag(&self) -> Option<String> {
        dmi::field("board_asset_tag")
    }

    pub(crate) fn name(&self) -> Option<String> {
        dmi::field("board_name").or_else(device_tree::name)
    }

    pub(crate) fn vendor_name(&self) -> Option<String> {
        dmi::field("board_vendor").or_else(device_tree::vendor)
    }

    pub(crate) fn version(&self) -> Option<String> {
        dmi::field("board_version")
    }

    pub(crate) fn serial_number(&self) -> Option<String> {
        dmi::field("board_serial")
    }
}
