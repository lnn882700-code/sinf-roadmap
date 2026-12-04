use crate::platform::windows::Sid;
use crate::sys::utils::HandleWrapper;
use crate::{ProcessRefreshKind, Uid};

use windows::Win32::Foundation::ERROR_INSUFFICIENT_BUFFER;
use windows::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
use windows::Win32::System::Memory::{GetProcessHeap, HEAP_ZERO_MEMORY, HeapAlloc, HeapFree};
use windows::Win32::System::Threading::OpenProcessToken;

use super::ProcessInner;

#[cfg(feature = "debug")]
use std::io;

struct HeapWrap<T>(*mut T);

impl<T> HeapWrap<T> {
    unsafe fn new(size: u32) -> Option<Self> {
        unsafe {
            let ptr = HeapAlloc(GetProcessHeap().ok()?, HEAP_ZERO_MEMORY, size as _) as *mut T;
            if ptr.is_null() {
                sinf_debug!("HeapAlloc failed");
                None
            } else {
                Some(Self(ptr))
            }
        }
    }
}

impl<T> Drop for HeapWrap<T> {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                if let Ok(heap) = GetProcessHeap() {
                    let _err = HeapFree(heap, Default::default(), Some(self.0.cast()));
                }
            }
        }
    }
}

pub(super) unsafe fn get_process_user_id(
    process: &mut ProcessInner,
    refresh_kind: ProcessRefreshKind,
) {
    let handle = match &process.handle {
        // Retrieve the pointer so the wrapping `Arc` need not be cloned.
        Some(handle) => ***handle,
        None => return,
    };

    if !refresh_kind
        .user()
        .needs_update(|| process.user_id.is_none())
    {
        return;
    }

    let mut token = Default::default();

    unsafe {
        if OpenProcessToken(handle, TOKEN_QUERY, &mut token).is_err() {
            sinf_debug!("OpenProcessToken failed");
            return;
        }

        let token = match HandleWrapper::new(token) {
            Some(token) => token,
            None => return,
        };

        let mut size = 0;

        if let Err(err) = GetTokenInformation(*token, TokenUser, None, 0, &mut size)
            && err.code() != ERROR_INSUFFICIENT_BUFFER.to_hresult()
        {
            sinf_debug!("GetTokenInformation failed, error: {:?}", err);
            return;
        }

        let ptu: HeapWrap<TOKEN_USER> = match HeapWrap::new(size) {
            Some(ptu) => ptu,
            None => return,
        };

        if let Err(_err) =
            GetTokenInformation(*token, TokenUser, Some(ptu.0.cast()), size, &mut size)
        {
            sinf_debug!(
                "GetTokenInformation failed (returned {_err:?}), error: {:?}",
                io::Error::last_os_error()
            );
            return;
        }

        // This check prevents a `Some` from being overwritten with a `None`.
        if let Some(uid) = Sid::from_psid((*ptu.0).User.Sid).map(Uid) {
            process.user_id = Some(uid);
        }
    }
}
