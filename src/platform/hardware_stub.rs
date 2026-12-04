use crate::Error;
use crate::hardware::Hardware;

pub(crate) fn load() -> Result<Hardware, Error> {
    Err(Error::Unsupported)
}
