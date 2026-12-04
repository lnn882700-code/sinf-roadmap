use std::ffi::c_void;
use std::mem::{MaybeUninit, size_of};
use std::path::PathBuf;
use std::ptr::null_mut;

use ntapi::ntrtl::RTL_USER_PROCESS_PARAMETERS;
use ntapi::ntwow64::{PEB32, RTL_USER_PROCESS_PARAMETERS32};
use windows::Wdk::System::Threading::{
    NtQueryInformationProcess, ProcessBasicInformation, ProcessWow64Information,
};
use windows::Win32::Foundation::{HMODULE, MAX_PATH};
use windows::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows::Win32::System::ProcessStatus::GetModuleFileNameExW;
use windows::Win32::System::Threading::{PEB, PROCESS_BASIC_INFORMATION};

use crate::sys::utils::HandleWrapper;
use crate::{Pid, ProcessRefreshKind};

use super::ProcessInner;

mod cmdline;
mod env;
mod paths;
mod read;

use self::cmdline::get_cmd_line;
use self::env::get_proc_env;
use self::paths::{get_cwd_and_root, null_terminated_wchar_to_string};

pub(super) unsafe fn get_exe(process_handler: &HandleWrapper) -> Option<PathBuf> {
    let mut exe_buf = [0u16; MAX_PATH as usize + 1];
    unsafe {
        GetModuleFileNameExW(
            Some(**process_handler),
            Some(HMODULE::default()),
            exe_buf.as_mut_slice(),
        );

        Some(PathBuf::from(null_terminated_wchar_to_string(&exe_buf)))
    }
}

fn has_anything_to_update(process: &ProcessInner, refresh_kind: ProcessRefreshKind) -> bool {
    refresh_kind.cmd().needs_update(|| process.cmd.is_empty())
        || refresh_kind
            .environ()
            .needs_update(|| process.environ.is_empty())
        || refresh_kind.cwd().needs_update(|| process.cwd.is_none())
        || refresh_kind.root().needs_update(|| process.root.is_none())
}

pub(super) unsafe fn get_process_params(
    process: &mut ProcessInner,
    refresh_kind: ProcessRefreshKind,
    refresh_parent: bool,
) {
    let has_anything_to_update = has_anything_to_update(process, refresh_kind);
    if !refresh_parent && !has_anything_to_update {
        return;
    }

    let handle = match process.handle.as_ref().map(|handle| handle.0) {
        Some(handle) => handle,
        None => return,
    };

    let mut pwow32info = MaybeUninit::<*const c_void>::uninit();
    unsafe {
        if NtQueryInformationProcess(
            handle,
            ProcessWow64Information,
            pwow32info.as_mut_ptr().cast(),
            size_of::<*const c_void>() as u32,
            null_mut(),
        )
        .is_err()
        {
            sinf_debug!("Unable to check WOW64 information about the process");
            return;
        }
        let pwow32info = pwow32info.assume_init();

        let pinfo = if refresh_parent || pwow32info.is_null() {
            let mut pbasicinfo = MaybeUninit::<PROCESS_BASIC_INFORMATION>::uninit();
            if NtQueryInformationProcess(
                handle,
                ProcessBasicInformation,
                pbasicinfo.as_mut_ptr().cast(),
                size_of::<PROCESS_BASIC_INFORMATION>() as u32,
                null_mut(),
            )
            .is_err()
            {
                sinf_debug!("Unable to get basic process information");
                return;
            }
            let pinfo = pbasicinfo.assume_init();

            let ppid: usize = pinfo.InheritedFromUniqueProcessId as _;
            let parent = if ppid != 0 {
                Some(Pid(pinfo.InheritedFromUniqueProcessId as _))
            } else {
                None
            };
            process.parent = parent;

            if !has_anything_to_update {
                return;
            }

            Some(pinfo)
        } else {
            None
        };

        if pwow32info.is_null() {
            let Some(pinfo) = pinfo else { return };

            let mut peb = MaybeUninit::<PEB>::uninit();
            if ReadProcessMemory(
                handle,
                pinfo.PebBaseAddress.cast(),
                peb.as_mut_ptr().cast(),
                size_of::<PEB>(),
                None,
            )
            .is_err()
            {
                sinf_debug!("Unable to read process PEB");
                return;
            }

            let peb = peb.assume_init();

            let mut proc_params = MaybeUninit::<RTL_USER_PROCESS_PARAMETERS>::uninit();
            if ReadProcessMemory(
                handle,
                peb.ProcessParameters.cast(),
                proc_params.as_mut_ptr().cast(),
                size_of::<RTL_USER_PROCESS_PARAMETERS>(),
                None,
            )
            .is_err()
            {
                sinf_debug!("Unable to read process parameters");
                return;
            }

            let proc_params = proc_params.assume_init();
            get_cmd_line(&proc_params, handle, refresh_kind, &mut process.cmd);
            get_proc_env(&proc_params, handle, refresh_kind, &mut process.environ);
            get_cwd_and_root(
                &proc_params,
                handle,
                refresh_kind,
                &mut process.cwd,
                &mut process.root,
            );
        } else {
            if !has_anything_to_update {
                return;
            }

            let mut peb32 = MaybeUninit::<PEB32>::uninit();
            if ReadProcessMemory(
                handle,
                pwow32info,
                peb32.as_mut_ptr().cast(),
                size_of::<PEB32>(),
                None,
            )
            .is_err()
            {
                sinf_debug!("Unable to read PEB32");
                return;
            }
            let peb32 = peb32.assume_init();

            let mut proc_params = MaybeUninit::<RTL_USER_PROCESS_PARAMETERS32>::uninit();
            if ReadProcessMemory(
                handle,
                peb32.ProcessParameters as *mut _,
                proc_params.as_mut_ptr().cast(),
                size_of::<RTL_USER_PROCESS_PARAMETERS32>(),
                None,
            )
            .is_err()
            {
                sinf_debug!("Unable to read 32 bit process parameters");
                return;
            }

            let proc_params = proc_params.assume_init();
            get_cmd_line(&proc_params, handle, refresh_kind, &mut process.cmd);
            get_proc_env(&proc_params, handle, refresh_kind, &mut process.environ);
            get_cwd_and_root(
                &proc_params,
                handle,
                refresh_kind,
                &mut process.cwd,
                &mut process.root,
            );
        }
    }
}
