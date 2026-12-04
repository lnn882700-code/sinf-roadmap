#[cfg(any(
    feature = "gpu",
    all(feature = "disk", target_os = "macos"),
    all(
        feature = "system",
        target_os = "macos",
        not(feature = "apple-sandbox")
    ),
    all(
        target_os = "macos",
        not(feature = "apple-sandbox"),
        feature = "component",
        any(target_arch = "x86", target_arch = "x86_64"),
    )
))]
mod io;
#[cfg(feature = "system")]
mod sysctl;

#[cfg(any(
    feature = "gpu",
    all(feature = "disk", target_os = "macos"),
    all(
        feature = "system",
        target_os = "macos",
        not(feature = "apple-sandbox")
    ),
    all(
        target_os = "macos",
        not(feature = "apple-sandbox"),
        feature = "component",
        any(target_arch = "x86", target_arch = "x86_64"),
    )
))]
pub(crate) use self::io::*;
#[cfg(feature = "system")]
pub(crate) use self::sysctl::*;
