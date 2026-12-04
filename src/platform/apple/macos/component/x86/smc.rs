use crate::sys::macos::ffi;

use libc::{c_char, c_int, c_void};
use objc2_io_kit::{IOConnectCallStructMethod, io_connect_t, kIOReturnSuccess};

use std::mem;

unsafe fn perform_call(
    conn: io_connect_t,
    index: c_int,
    input_structure: *const ffi::KeyData_t,
    output_structure: *mut ffi::KeyData_t,
) -> i32 {
    let mut structure_output_size = mem::size_of::<ffi::KeyData_t>();

    unsafe {
        IOConnectCallStructMethod(
            conn,
            index as u32,
            input_structure.cast(),
            mem::size_of::<ffi::KeyData_t>(),
            output_structure.cast(),
            &mut structure_output_size,
        )
    }
}

// Adapted from https://github.com/lavoiesl/osx-cpu-temp/blob/master/smc.c#L28
#[inline]
fn strtoul(s: &[i8]) -> u32 {
    unsafe {
        ((*s.get_unchecked(0) as u32) << (3u32 << 3))
            + ((*s.get_unchecked(1) as u32) << (2u32 << 3))
            + ((*s.get_unchecked(2) as u32) << (1u32 << 3))
            + (*s.get_unchecked(3) as u32)
    }
}

#[inline]
unsafe fn ultostr(s: *mut c_char, val: u32) {
    unsafe {
        *s.offset(0) = ((val >> 24) % 128) as i8;
        *s.offset(1) = ((val >> 16) % 128) as i8;
        *s.offset(2) = ((val >> 8) % 128) as i8;
        *s.offset(3) = (val % 128) as i8;
        *s.offset(4) = 0;
    }
}

pub(super) unsafe fn get_key_size(
    con: io_connect_t,
    key: &[i8],
) -> Result<(ffi::KeyData_t, ffi::Val_t), i32> {
    unsafe {
        let mut input_structure: ffi::KeyData_t = mem::zeroed::<ffi::KeyData_t>();
        let mut output_structure: ffi::KeyData_t = mem::zeroed::<ffi::KeyData_t>();
        let mut val: ffi::Val_t = mem::zeroed::<ffi::Val_t>();

        input_structure.key = strtoul(key);
        input_structure.data8 = ffi::SMC_CMD_READ_KEYINFO;

        let result = perform_call(
            con,
            ffi::KERNEL_INDEX_SMC,
            &input_structure,
            &mut output_structure,
        );
        if result != kIOReturnSuccess {
            return Err(result);
        }

        val.data_size = output_structure.key_info.data_size;
        ultostr(
            val.data_type.as_mut_ptr(),
            output_structure.key_info.data_type,
        );
        input_structure.key_info.data_size = val.data_size;
        input_structure.data8 = ffi::SMC_CMD_READ_BYTES;
        Ok((input_structure, val))
    }
}

unsafe fn read_key(
    con: io_connect_t,
    input_structure: &ffi::KeyData_t,
    mut val: ffi::Val_t,
) -> Result<ffi::Val_t, i32> {
    unsafe {
        let mut output_structure: ffi::KeyData_t = mem::zeroed::<ffi::KeyData_t>();

        #[allow(non_upper_case_globals)]
        match perform_call(
            con,
            ffi::KERNEL_INDEX_SMC,
            input_structure,
            &mut output_structure,
        ) {
            kIOReturnSuccess => {
                libc::memcpy(
                    val.bytes.as_mut_ptr() as *mut c_void,
                    output_structure.bytes.as_mut_ptr() as *mut c_void,
                    mem::size_of::<[u8; 32]>(),
                );
                Ok(val)
            }
            result => Err(result),
        }
    }
}

pub(super) fn get_temperature_inner(
    con: io_connect_t,
    input_structure: &ffi::KeyData_t,
    original_val: &ffi::Val_t,
) -> Option<f32> {
    unsafe {
        if let Ok(val) = read_key(con, input_structure, (*original_val).clone())
            && val.data_size > 0
            && libc::strcmp(val.data_type.as_ptr(), c"sp78".as_ptr()) == 0
        {
            // Convert the sp78 value to a temperature.
            let x = (i32::from(val.bytes[0]) << 6) + (i32::from(val.bytes[1]) >> 2);
            return Some(x as f32 / 64f32);
        }
    }
    None
}

pub(super) fn get_temperature(con: io_connect_t, key: &[i8]) -> Option<f32> {
    unsafe {
        let (input_structure, val) = get_key_size(con, key).ok()?;
        get_temperature_inner(con, &input_structure, &val)
    }
}
