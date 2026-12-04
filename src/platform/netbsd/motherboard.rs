use super::utils::get_sys_value_str_by_name;
use crate::Error;

// FIXME: verify these DMI MIB names on NetBSD.
const ASSET_TAG: &[u8] = b"machdep.dmi.board-asset-tag\0";
const NAME: &[u8] = b"machdep.dmi.board-product\0";
const VENDOR: &[u8] = b"machdep.dmi.board-vendor\0";
const VERSION: &[u8] = b"machdep.dmi.board-version\0";
const SERIAL_NUMBER: &[u8] = b"machdep.dmi.board-serial\0";

pub(crate) struct MotherboardInner;

impl MotherboardInner {
    pub(crate) fn new() -> Result<Self, Error> {
        Err(Error::Unsupported)
    }

    pub(crate) fn asset_tag(&self) -> Option<String> {
        get_sys_value_str_by_name(ASSET_TAG)
    }

    pub(crate) fn name(&self) -> Option<String> {
        get_sys_value_str_by_name(NAME)
    }

    pub(crate) fn vendor_name(&self) -> Option<String> {
        get_sys_value_str_by_name(VENDOR)
    }

    pub(crate) fn version(&self) -> Option<String> {
        get_sys_value_str_by_name(VERSION)
    }

    pub(crate) fn serial_number(&self) -> Option<String> {
        get_sys_value_str_by_name(SERIAL_NUMBER)
    }
}
