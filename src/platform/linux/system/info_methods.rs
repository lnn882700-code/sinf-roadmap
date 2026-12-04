use super::state::boot_time;
use super::*;

impl SystemInner {
    pub(crate) fn uptime() -> Result<u64, Error> {
        if cfg!(not(target_os = "android"))
            && let Ok(content) = get_all_utf8_data("/proc/uptime", 50)
            && let Some(uptime) = content.split('.').next().and_then(|t| t.parse().ok())
        {
            Ok(uptime)
        } else {
            Self::uptime_with_sinf()
        }
    }

    fn uptime_with_sinf() -> Result<u64, Error> {
        ffi::sysinfo_uptime().ok_or_else(|| Error::from("system info call failed"))
    }

    pub(crate) fn boot_time() -> Result<u64, Error> {
        boot_time()
    }

    pub(crate) fn load_average() -> Result<LoadAvg, Error> {
        let mut s = String::new();
        File::open("/proc/loadavg").and_then(|mut f| f.read_to_string(&mut s))?;
        let loads = s
            .trim()
            .split(' ')
            .take(3)
            .filter_map(|val| val.parse::<f64>().ok())
            .collect::<Vec<f64>>();
        Ok(match *loads.as_slice() {
            [one, five, fifteen, ..] => LoadAvg { one, five, fifteen },
            [one, five] => LoadAvg {
                one,
                five,
                fifteen: 0.,
            },
            [one] => LoadAvg {
                one,
                five: 0.,
                fifteen: 0.,
            },
            [] => LoadAvg {
                one: 0.,
                five: 0.,
                fifteen: 0.,
            },
        })
    }

    #[cfg(not(target_os = "android"))]
    pub(crate) fn name() -> Result<String, Error> {
        match get_system_info_linux(
            InfoType::Name,
            Path::new("/etc/os-release"),
            Path::new("/etc/lsb-release"),
        ) {
            Some(info) => Ok(info),
            None => Err(Error::Other("failed to retrieve system name".into())),
        }
    }

    #[cfg(target_os = "android")]
    pub(crate) fn name() -> Result<String, Error> {
        match get_system_info_android(InfoType::Name) {
            Some(info) => Ok(info),
            None => Err(Error::Other("failed to retrieve system name".into())),
        }
    }

    #[cfg(not(target_os = "android"))]
    pub(crate) fn long_os_version() -> Result<String, Error> {
        let mut long_name = "Linux".to_owned();

        let distro_name = Self::name();
        let distro_version = Self::os_version();
        if let Ok(distro_version) = &distro_version {
            // Example: "Linux (Ubuntu 24.04)".
            long_name.push_str(" (");
            long_name.push_str(distro_name.as_deref().unwrap_or("unknown"));
            long_name.push(' ');
            long_name.push_str(distro_version);
            long_name.push(')');
        } else if let Ok(distro_name) = &distro_name {
            // Example: "Linux (Ubuntu)".
            long_name.push_str(" (");
            long_name.push_str(distro_name);
            long_name.push(')');
        }

        Ok(long_name)
    }

    #[cfg(target_os = "android")]
    pub(crate) fn long_os_version() -> Result<String, Error> {
        let mut long_name = "Android".to_owned();

        if let Ok(os_version) = Self::os_version() {
            long_name.push(' ');
            long_name.push_str(&os_version);
        }

        // Android's name() comes from the system property "ro.product.model", documented as "The end-user-visible name for the end product".
        if let Ok(product_name) = Self::name() {
            long_name.push_str(" on ");
            long_name.push_str(&product_name);
        }

        Ok(long_name)
    }

    pub(crate) fn host_name() -> Result<String, Error> {
        ffi::hostname().ok_or_else(|| Error::Other("failed to retrieve host name".into()))
    }

    pub(crate) fn kernel_version() -> Result<String, Error> {
        ffi::uname()
            .map(|info| info.release)
            .ok_or_else(|| Error::Other("failed to retrieve kernel version".into()))
    }

    #[cfg(not(target_os = "android"))]
    pub(crate) fn os_version() -> Result<String, Error> {
        match get_system_info_linux(
            InfoType::OsVersion,
            Path::new("/etc/os-release"),
            Path::new("/etc/lsb-release"),
        ) {
            Some(info) => Ok(info),
            None => Err(Error::Other("failed to retrieve OS version".into())),
        }
    }

    #[cfg(target_os = "android")]
    pub(crate) fn os_version() -> Result<String, Error> {
        match get_system_info_android(InfoType::OsVersion) {
            Some(info) => Ok(info),
            None => Err(Error::Other("failed to retrieve OS version".into())),
        }
    }

    #[cfg(not(target_os = "android"))]
    pub(crate) fn distribution_id() -> String {
        get_system_info_linux(
            InfoType::DistributionID,
            Path::new("/etc/os-release"),
            Path::new(""),
        )
        .unwrap_or_else(|| std::env::consts::OS.to_owned())
    }

    #[cfg(target_os = "android")]
    pub(crate) fn distribution_id() -> String {
        // get_system_info_android does not support InfoType::DistributionID and always returns None.
        get_system_info_android(InfoType::DistributionID)
            .unwrap_or_else(|| std::env::consts::OS.to_owned())
    }

    #[cfg(not(target_os = "android"))]
    pub(crate) fn distribution_id_like() -> Vec<String> {
        system_info_as_list(get_system_info_linux(
            InfoType::DistributionIDLike,
            Path::new("/etc/os-release"),
            Path::new(""),
        ))
    }

    #[cfg(target_os = "android")]
    pub(crate) fn distribution_id_like() -> Vec<String> {
        // get_system_info_android does not support InfoType::DistributionIDLike and always returns None.
        system_info_as_list(get_system_info_android(InfoType::DistributionIDLike))
    }

    #[cfg(not(target_os = "android"))]
    pub(crate) fn kernel_name() -> Option<&'static str> {
        Some("Linux")
    }

    #[cfg(target_os = "android")]
    pub(crate) fn kernel_name() -> Option<&'static str> {
        Some("Android kernel")
    }

    pub(crate) fn cpu_arch() -> Option<String> {
        ffi::uname().map(|info| info.machine)
    }

    pub(crate) fn physical_core_count() -> Result<usize, Error> {
        get_physical_core_count()
    }

    pub(crate) fn refresh_cpu_list(&mut self, refresh_kind: CpuRefreshKind) {
        self.cpus = CpusWrapper::new();
        self.refresh_cpu_specifics(refresh_kind);
    }

    pub(crate) fn open_files_limit() -> Result<usize, Error> {
        ffi::open_files_limit()
            .map(|limit| limit as usize)
            .ok_or_else(|| Error::Other("failed to retrieve open files limit".into()))
    }
}
