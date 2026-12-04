use std::collections::HashMap;

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Performance::{
    PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PdhAddEnglishCounterW,
    PdhCollectQueryData, PdhGetFormattedCounterArrayW,
};
use windows::core::PCWSTR;

pub(super) unsafe fn get_english_counter(query: PDH_HQUERY, name: &str) -> Option<PDH_HCOUNTER> {
    let key = name
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();

    let mut counter = PDH_HCOUNTER::default();
    unsafe {
        let ret = PdhAddEnglishCounterW(query, PCWSTR::from_raw(key.as_ptr()), 0, &mut counter);
        if ret == ERROR_SUCCESS.0 && !counter.is_invalid() {
            Some(counter)
        } else {
            sinf_debug!("`PdhAddEnglishCounterW` failed to add counter `{name}`: {ret:x}");
            None
        }
    }
}

pub(super) unsafe fn query_gpu_utilization(
    query: PDH_HQUERY,
    gpu_query: PDH_HCOUNTER,
) -> HashMap<(i32, u32), f32> {
    let mut result = HashMap::new();
    let mut buffer_size = 0u32;
    let mut item_count = 0u32;

    unsafe {
        PdhCollectQueryData(query);

        PdhGetFormattedCounterArrayW(
            gpu_query,
            PDH_FMT_DOUBLE,
            &mut buffer_size,
            &mut item_count,
            None,
        );

        if buffer_size == 0 || item_count == 0 {
            return result;
        }
        let mut buffer = vec![0u8; buffer_size as usize];

        let status = PdhGetFormattedCounterArrayW(
            gpu_query,
            PDH_FMT_DOUBLE,
            &mut buffer_size,
            &mut item_count,
            Some(buffer.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W),
        );

        if status != ERROR_SUCCESS.0 {
            return result;
        }
        let items = std::slice::from_raw_parts(
            buffer.as_ptr() as *const PDH_FMT_COUNTERVALUE_ITEM_W,
            item_count as usize,
        );

        for item in items {
            let name = PCWSTR(item.szName.0).to_string().unwrap_or_default();

            let value = item.FmtValue.Anonymous.doubleValue as f32;

            if let Some(pos) = name.find("luid_0x") {
                let s = &name[pos + 7..];

                let mut parts = s.split('_');

                let high_hex = parts.next().unwrap_or("0");
                let low_hex = parts
                    .next()
                    .and_then(|s| s.strip_prefix("0x"))
                    .unwrap_or("0");

                if let (Ok(high), Ok(low)) = (
                    u32::from_str_radix(high_hex, 16),
                    u32::from_str_radix(low_hex, 16),
                ) {
                    *result.entry((high as i32, low)).or_insert(0.0) += value;
                }
            }
        }
    }

    result
}
