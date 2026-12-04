use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;

use windows::Win32::Foundation::HANDLE;

use super::read::RtlUserProcessParameters;
use crate::ProcessRefreshKind;

pub(super) fn get_proc_env<T: RtlUserProcessParameters>(
    params: &T,
    handle: HANDLE,
    refresh_kind: ProcessRefreshKind,
    environ: &mut Vec<OsString>,
) {
    if !refresh_kind.environ().needs_update(|| environ.is_empty()) {
        return;
    }
    match params.get_environ(handle) {
        Ok(buffer) => {
            let Some(equals) = "=".encode_utf16().next() else {
                sinf_debug!("not found `=` while trying to parse proc variable");
                return;
            };
            let raw_env = buffer;
            environ.clear();
            let mut begin = 0;
            while let Some(offset) = raw_env[begin..].iter().position(|&c| c == 0) {
                let end = begin + offset;
                if raw_env[begin..end].contains(&equals) {
                    environ.push(OsString::from_wide(&raw_env[begin..end]));
                    begin = end + 1;
                } else {
                    break;
                }
            }
        }
        Err(_e) => {
            sinf_debug!("get_proc_env failed to get data: {}", _e);
            environ.clear();
        }
    }
}
