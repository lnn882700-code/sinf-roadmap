use std::collections::HashMap;
use std::mem;

use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, HANDLE};
use windows::Win32::System::Performance::{
    PDH_FMT_COUNTERVALUE, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PERF_DETAIL_NOVICE,
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhEnumObjectsW,
    PdhGetFormattedCounterValue, PdhOpenQueryW, PdhRemoveCounter,
};
use windows::core::PCWSTR;

struct Counter {
    /// Reference count for this counter.
    count: usize,
    /// Handle to the counter.
    key: PDH_HCOUNTER,
}

unsafe impl Send for Counter {}
unsafe impl Sync for Counter {}

impl Drop for Counter {
    fn drop(&mut self) {
        unsafe {
            PdhRemoveCounter(self.key);
        }
    }
}

struct InternalQuery {
    query: PDH_HQUERY,
    event: HANDLE,
    /// Maps a counter query to `(number of users, counter)`.
    data: HashMap<String, Counter>,
}

unsafe impl Send for InternalQuery {}
unsafe impl Sync for InternalQuery {}

impl Drop for InternalQuery {
    fn drop(&mut self) {
        unsafe {
            // Remove all counters before closing the query.
            self.data.clear();

            if !self.event.is_invalid() {
                let _err = CloseHandle(self.event);
            }

            if !self.query.is_invalid() {
                PdhCloseQuery(self.query);
            }
        }
    }
}

pub(crate) struct Query {
    internal: InternalQuery,
}

impl Query {
    pub fn new(force_reload: bool) -> Option<Query> {
        let mut query = PDH_HQUERY::default();
        unsafe {
            if force_reload {
                PdhEnumObjectsW(
                    PCWSTR::null(),
                    PCWSTR::null(),
                    None,
                    &mut 0,
                    PERF_DETAIL_NOVICE,
                    true,
                );
            }
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) == ERROR_SUCCESS.0 {
                let q = InternalQuery {
                    query,
                    event: HANDLE::default(),
                    data: HashMap::new(),
                };
                Some(Query { internal: q })
            } else {
                sinf_debug!("Query::new: PdhOpenQueryW failed");
                None
            }
        }
    }

    #[allow(clippy::ptr_arg)]
    pub fn get(&self, name: &str) -> Option<f32> {
        if let Some(counter) = self.internal.data.get(name) {
            unsafe {
                let mut display_value = mem::MaybeUninit::<PDH_FMT_COUNTERVALUE>::uninit();

                return if PdhGetFormattedCounterValue(
                    counter.key,
                    PDH_FMT_DOUBLE,
                    None,
                    display_value.as_mut_ptr(),
                ) == ERROR_SUCCESS.0
                {
                    let display_value = display_value.assume_init();
                    Some(display_value.Anonymous.doubleValue as f32)
                } else {
                    sinf_debug!("Query::get: PdhGetFormattedCounterValue failed");
                    Some(0.)
                };
            }
        }
        None
    }

    #[cfg(feature = "gpu")]
    pub fn get_array(&self, name: &str) -> Option<Vec<f32>> {
        use windows::Win32::System::Performance::{
            PDH_FMT_COUNTERVALUE_ITEM_W, PdhGetFormattedCounterArrayW,
        };

        let counter = self.internal.data.get(name)?;

        let mut buffer_size = 0u32;
        let mut item_count = 0u32;

        unsafe {
            PdhGetFormattedCounterArrayW(
                counter.key,
                PDH_FMT_DOUBLE,
                &mut buffer_size,
                &mut item_count,
                None,
            );

            if buffer_size == 0 || item_count == 0 {
                return None;
            }

            let mut buffer = vec![0u8; buffer_size as usize];

            let status = PdhGetFormattedCounterArrayW(
                counter.key,
                PDH_FMT_DOUBLE,
                &mut buffer_size,
                &mut item_count,
                Some(buffer.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W),
            );

            if status != ERROR_SUCCESS.0 {
                return None;
            }
            let items = std::slice::from_raw_parts(
                buffer.as_ptr() as *const PDH_FMT_COUNTERVALUE_ITEM_W,
                item_count as usize,
            );
            let mut output = Vec::with_capacity(items.len());
            for item in items {
                output.push(item.FmtValue.Anonymous.doubleValue as f32)
            }
            Some(output)
        }
    }

    #[allow(clippy::ptr_arg)]
    pub fn add_english_counter(&mut self, name: &str) -> bool {
        if let Some(counter) = self.internal.data.get_mut(name) {
            counter.count += 1;
            return true;
        }
        unsafe {
            let mut key = PDH_HCOUNTER::default();
            let counter_key = name
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>();
            let ret = PdhAddEnglishCounterW(
                self.internal.query,
                PCWSTR::from_raw(counter_key.as_ptr()),
                0,
                &mut key,
            );
            if ret == ERROR_SUCCESS.0 {
                self.internal
                    .data
                    .insert(name.to_owned(), Counter { count: 1, key });
            } else {
                sinf_debug!(
                    "Query::add_english_counter: failed to add counter {name:?}: {ret:x}...",
                );
                return false;
            }
        }
        true
    }

    #[cfg(feature = "gpu")]
    pub fn remove_counter(&mut self, name: &str) {
        let mut need_removal = false;
        if let Some(counter) = self.internal.data.get_mut(name) {
            counter.count -= 1;
            need_removal = counter.count < 1;
        }
        if need_removal {
            self.internal.data.remove(name);
        }
    }

    pub fn refresh(&self) {
        unsafe {
            if PdhCollectQueryData(self.internal.query) != ERROR_SUCCESS.0 {
                sinf_debug!("failed to refresh CPU data");
            }
        }
    }
}
