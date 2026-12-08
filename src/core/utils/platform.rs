// Unknown defaults to Desktop
pub enum Platform {
    Desktop,
    Mobile,
    Unknown,
}

pub enum OperatingSystem {
    Android,
    Ios,
    Windows,
    MacOs,
    Linux,
    Unknown,
}

pub fn os() -> OperatingSystem {
    #[cfg(target_os = "android")]
    {
        OperatingSystem::Android
    }

    #[cfg(target_os = "ios")]
    {
        OperatingSystem::Ios
    }

    #[cfg(target_os = "windows")]
    {
        OperatingSystem::Windows
    }

    #[cfg(target_os = "macos")]
    {
        OperatingSystem::MacOs
    }

    #[cfg(target_os = "linux")]
    {
        OperatingSystem::Linux
    }

    #[cfg(not(any(
        target_os = "android",
        target_os = "ios",
        target_os = "windows",
        target_os = "macos",
        target_os = "linux"
    )))]
    {
        OperatingSystem::Unknown
    }
}

pub fn get() -> Platform {
    match os() {
        OperatingSystem::Android | OperatingSystem::Ios => Platform::Mobile,
        OperatingSystem::Linux | OperatingSystem::MacOs | OperatingSystem::Windows => {
            Platform::Desktop
        }
        OperatingSystem::Unknown => Platform::Unknown,
    }
}

pub fn is_mobile() -> bool {
    matches!(get(), Platform::Mobile)
}

pub fn is_desktop() -> bool {
    matches!(get(), Platform::Desktop | Platform::Unknown)
}

pub fn is_ios() -> bool {
    matches!(os(), OperatingSystem::Ios)
}

pub fn is_android() -> bool {
    matches!(os(), OperatingSystem::Android)
}

pub fn is_linux() -> bool {
    matches!(os(), OperatingSystem::Linux)
}

pub fn is_macos() -> bool {
    matches!(os(), OperatingSystem::MacOs)
}

pub fn is_windows() -> bool {
    matches!(os(), OperatingSystem::Windows)
}
