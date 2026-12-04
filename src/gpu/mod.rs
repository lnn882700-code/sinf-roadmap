#![forbid(unsafe_code)]

mod device;
mod gpus;
mod pci;
mod vendor;

pub use self::device::Gpu;
pub use self::gpus::Gpus;
pub use self::pci::PCI;

#[cfg(any(
    windows,
    target_os = "linux",
    target_os = "android",
    target_os = "macos",
    target_os = "ios",
))]
pub(crate) use self::vendor::gpu_vendor_name;
