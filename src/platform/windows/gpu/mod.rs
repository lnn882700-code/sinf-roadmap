use std::mem::MaybeUninit;

use windows::Win32::Foundation::{ERROR_SUCCESS, LUID};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO,
    IDXGIAdapter3, IDXGIFactory6,
};
use windows::Win32::System::Performance::{
    PDH_HCOUNTER, PDH_HQUERY, PdhCloseQuery, PdhOpenQueryW, PdhRemoveCounter,
};
use windows::core::{Interface, PCWSTR};

use crate::{Gpu, PCI};

mod adapter;
mod devices;
mod pdh;

use self::adapter::LUIDAdapter;
use self::devices::{get_all_pcis, utf16_to_string};
use self::pdh::{get_english_counter, query_gpu_utilization};

pub(crate) struct GpuInner {
    total_memory: Option<u64>,
    used_memory: Option<u64>,
    usage: Option<f32>,
    model: Option<String>,
    vendor: Option<String>,
    pci: PCI,
    pub(crate) updated: bool,
    luid: LUID,
}

impl GpuInner {
    pub(crate) fn pci(&self) -> &PCI {
        &self.pci
    }
    pub(crate) fn vendor(&self) -> Option<&str> {
        self.vendor.as_deref()
    }
    pub(crate) fn model(&self) -> Option<&str> {
        self.model.as_deref()
    }
    pub(crate) fn usage(&self) -> Option<f32> {
        self.usage
    }
    pub(crate) fn total_memory(&self) -> Option<u64> {
        self.total_memory
    }
    pub(crate) fn used_memory(&self) -> Option<u64> {
        self.used_memory
    }
}

// SAFETY: PDH query handles are process-wide and are only mutated through
// `GpusInner::refresh(&mut self)`. Public shared access only reads cached GPUs.
unsafe impl Send for GpusInner {}
// SAFETY: See the `Send` impl above; no shared reference calls PDH.
unsafe impl Sync for GpusInner {}

pub(crate) struct GpusInner {
    pub(crate) gpus: Vec<Gpu>,
    query: Option<PDH_HQUERY>,
    gpu_query: Option<PDH_HCOUNTER>,
}

impl Drop for GpusInner {
    fn drop(&mut self) {
        if let Some(gpu_query) = self.gpu_query
            && !gpu_query.is_invalid()
        {
            unsafe {
                PdhRemoveCounter(gpu_query);
            }
        }
        if let Some(query) = self.query
            && !query.is_invalid()
        {
            unsafe {
                PdhCloseQuery(query);
            }
        }
    }
}

impl GpusInner {
    pub(crate) fn new() -> Result<Self, crate::Error> {
        unsafe {
            let mut ret = GpusInner {
                gpus: Vec::new(),
                query: None,
                gpu_query: None,
            };
            let mut query = PDH_HQUERY::default();
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) == ERROR_SUCCESS.0 {
                ret.gpu_query =
                    get_english_counter(query, r"\GPU Engine(*)\Utilization Percentage");
                ret.query = Some(query);
            }
            Ok(ret)
        }
    }

    pub(crate) fn refresh(&mut self) {
        unsafe {
            let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory6>() else {
                return;
            };

            let mut pcis = None;
            let mut index = 0;
            while let Ok(adapter) = factory.EnumAdapters1(index) {
                index += 1;

                let Ok(desc) = adapter.GetDesc1() else {
                    continue;
                };
                let gpu = match self
                    .gpus
                    .iter_mut()
                    .find(|gpu| gpu.inner.luid == desc.AdapterLuid)
                {
                    Some(gpu) => {
                        gpu.inner.updated = true;
                        &mut gpu.inner
                    }
                    None => {
                        if pcis.is_none() {
                            pcis = get_all_pcis();
                        }
                        if let Some(ref pcis) = pcis
                            && let Some(addr) = LUIDAdapter::new(desc.AdapterLuid)
                                .and_then(|adapter| adapter.query())
                            // The `addr` information is not used directly because it may report a "fake" GPU; the PCI list provides the filtering.
                            && let Some(pci) = pcis.iter().find(|pci| {
                                pci.bus == addr.BusNumber
                                    && pci.device == addr.DeviceNumber
                                    && pci.function == addr.FunctionNumber
                            })
                        {
                            let gpu = GpuInner {
                                pci: pci.clone(),
                                vendor: crate::gpu::gpu_vendor_name(desc.VendorId)
                                    .map(|v| v.to_owned()),
                                model: Some(utf16_to_string(&desc.Description)),
                                total_memory: None,
                                used_memory: None,
                                usage: None,
                                updated: true,
                                luid: desc.AdapterLuid,
                            };
                            self.gpus.push(Gpu { inner: gpu });
                            &mut self.gpus.last_mut().unwrap().inner
                        } else {
                            continue;
                        }
                    }
                };

                gpu.total_memory = Some(desc.DedicatedVideoMemory as u64);

                if let Ok(adapter3) = adapter.cast::<IDXGIAdapter3>() {
                    let mut mem = MaybeUninit::<DXGI_QUERY_VIDEO_MEMORY_INFO>::uninit();
                    if adapter3
                        .QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, mem.as_mut_ptr())
                        .is_ok()
                    {
                        let mem = mem.assume_init();
                        gpu.used_memory = Some(mem.CurrentUsage);
                    }
                }
            }

            // Query the usage percentage of each GPU, when available.
            if let Some(query) = self.query
                && let Some(gpu_query) = self.gpu_query
                && self.gpus.iter().any(|gpu| gpu.inner.updated)
            {
                let util = query_gpu_utilization(query, gpu_query);
                for gpu in self.gpus.iter_mut().filter(|gpu| gpu.inner.updated) {
                    gpu.inner.usage = util
                        .get(&(gpu.inner.luid.HighPart, gpu.inner.luid.LowPart))
                        .copied();
                }
            }
        }
    }
}
