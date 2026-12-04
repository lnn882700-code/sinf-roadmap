use crate::Error;
use crate::sys::utils::get_kenv_var;

const ASSET_TAG: &[u8] = b"smbios.planar.tag\0";
const NAME: &[u8] = b"smbios.planar.product\0";
const VENDOR: &[u8] = b"smbios.planar.maker\0";
const VERSION: &[u8] = b"smbios.planar.version\0";
const SERIAL_NUMBER: &[u8] = b"smbios.planar.serial\0";

pub(crate) struct MotherboardInner;

impl MotherboardInner {
    pub(crate) fn new() -> Result<Self, Error> {
        Ok(Self)
    }

    pub(crate) fn asset_tag(&self) -> Option<String> {
        get_kenv_var(ASSET_TAG)
    }

    pub(crate) fn name(&self) -> Option<String> {
        get_kenv_var(NAME)
    }

    pub(crate) fn vendor_name(&self) -> Option<String> {
        get_kenv_var(VENDOR)
    }

    pub(crate) fn version(&self) -> Option<String> {
        get_kenv_var(VERSION)
    }

    pub(crate) fn serial_number(&self) -> Option<String> {
        get_kenv_var(SERIAL_NUMBER)
    }
}
