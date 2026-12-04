/// Hidden helpers for fuzzing. Not part of the stable API.
#[cfg(all(feature = "fuzzing", target_os = "linux"))]
#[doc(hidden)]
pub mod fuzzing {
    /// Fuzzes the DMI memory-device parser.
    pub fn dmi(data: &[u8]) -> usize {
        crate::sys::hardware::fuzz_dmi(data)
    }

    /// Fuzzes the EDID parser.
    pub fn edid(data: &[u8]) -> bool {
        crate::sys::hardware::fuzz_edid(data)
    }

    /// Fuzzes the `/proc/<pid>/stat` parser.
    pub fn proc_stat(data: &[u8]) {
        crate::sys::process::fuzz_parse_stat(data)
    }

    /// Fuzzes the `/proc/diskstats` parser.
    pub fn diskstats(data: &str) -> usize {
        crate::sys::disk::fuzz_diskstats(data)
    }
}
