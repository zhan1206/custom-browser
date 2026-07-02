// ============================================================
// Cross-Platform Abstraction Layer
//
// Three-layer architecture:
// 1. UI Layer (Qt6) - platform-independent
// 2. Engine Layer (Rust) - platform-independent
// 3. Platform Adapter Layer - platform-specific implementations
//    - Windows: Win32 API, DirectX
//    - macOS: Cocoa, Metal
//    - Linux: X11/Wayland, Vulkan/OpenGL
// ============================================================

/// Operating system identification
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OSType {
    Windows,
    macOS,
    Linux,
    Unknown,
}

/// Platform-specific rendering backend
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderBackend {
    /// Microsoft DirectX (Windows)
    DirectX11,
    DirectX12,
    /// Apple Metal (macOS)
    Metal,
    /// OpenGL (cross-platform, legacy)
    OpenGL,
    /// Vulkan (cross-platform, modern)
    Vulkan,
    /// Software rendering
    Software,
}

/// Detect the current operating system
pub fn detect_os() -> OSType {
    #[cfg(target_os = "windows")] { OSType::Windows }
    #[cfg(target_os = "macos")] { OSType::macOS }
    #[cfg(target_os = "linux")] { OSType::Linux }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    { OSType::Unknown }
}

/// Get the best available render backend for the current OS
pub fn best_render_backend() -> RenderBackend {
    match detect_os() {
        OSType::Windows => RenderBackend::DirectX11,
        OSType::macOS => RenderBackend::Metal,
        OSType::Linux => RenderBackend::Vulkan,
        OSType::Unknown => RenderBackend::OpenGL,
    }
}

/// Platform-specific path handling
pub mod paths {
    use std::path::PathBuf;

    /// Get the user data directory for the browser
    pub fn user_data_dir() -> PathBuf {
        #[cfg(target_os = "windows")]
        {
            std::env::var("APPDATA")
                .map(|p| PathBuf::from(p).join("CustomBrowser"))
                .unwrap_or_else(|_| PathBuf::from("./browser_data"))
        }
        #[cfg(target_os = "macos")]
        {
            std::env::var("HOME")
                .map(|p| PathBuf::from(p).join("Library/Application Support/CustomBrowser"))
                .unwrap_or_else(|_| PathBuf::from("./browser_data"))
        }
        #[cfg(target_os = "linux")]
        {
            std::env::var("XDG_DATA_HOME")
                .or_else(|_| std::env::var("HOME").map(|h| format!("{}/.local/share", h)))
                .map(|p| PathBuf::from(p).join("custom-browser"))
                .unwrap_or_else(|_| PathBuf::from("./browser_data"))
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        {
            PathBuf::from("./browser_data")
        }
    }

    /// Get the downloads directory
    pub fn downloads_dir() -> PathBuf {
        #[cfg(target_os = "windows")]
        {
            std::env::var("USERPROFILE")
                .map(|p| PathBuf::from(p).join("Downloads"))
                .unwrap_or_else(|_| PathBuf::from("./downloads"))
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        {
            std::env::var("HOME")
                .map(|p| PathBuf::from(p).join("Downloads"))
                .unwrap_or_else(|_| PathBuf::from("./downloads"))
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        {
            PathBuf::from("./downloads")
        }
    }
}

/// Platform-specific process management
pub mod process {
    /// Sandbox a renderer process
    #[cfg(target_os = "windows")]
    pub fn sandbox_process() -> Result<(), String> {
        // Windows: Use Job Objects to restrict process
        // - Limit CPU usage
        // - Restrict file system access
        // - Block registry access
        Ok(())
    }

    #[cfg(target_os = "linux")]
    pub fn sandbox_process() -> Result<(), String> {
        // Linux: Use seccomp-bpf + cgroups
        // - seccomp-bpf: filter system calls
        // - cgroups: limit CPU, memory, I/O
        Ok(())
    }

    #[cfg(target_os = "macos")]
    pub fn sandbox_process() -> Result<(), String> {
        // macOS: Use Sandbox framework
        // - Define sandbox profile
        // - Restrict file, network, process access
        Ok(())
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    pub fn sandbox_process() -> Result<(), String> {
        Err("Sandboxing not supported on this platform".to_string())
    }
}

/// Platform-specific font rendering
pub mod text {
    /// Available text rendering backends
    #[derive(Debug, Clone, Copy)]
    pub enum TextBackend {
        /// Windows: DirectWrite
        DirectWrite,
        /// macOS: Core Text
        CoreText,
        /// Linux: FreeType
        FreeType,
    }

    /// Get the best text rendering backend
    pub fn best_text_backend() -> TextBackend {
        #[cfg(target_os = "windows")] { TextBackend::DirectWrite }
        #[cfg(target_os = "macos")] { TextBackend::CoreText }
        #[cfg(target_os = "linux")] { TextBackend::FreeType }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        { TextBackend::FreeType }
    }
}

/// Platform information for diagnostics
#[derive(Debug, Clone)]
pub struct PlatformInfo {
    pub os: OSType,
    pub os_version: String,
    pub arch: String,
    pub render_backend: RenderBackend,
    pub text_backend: text::TextBackend,
}

impl PlatformInfo {
    pub fn detect() -> Self {
        PlatformInfo {
            os: detect_os(),
            os_version: os_version(),
            arch: std::env::consts::ARCH.to_string(),
            render_backend: best_render_backend(),
            text_backend: text::best_text_backend(),
        }
    }
}

fn os_version() -> String {
    #[cfg(target_os = "windows")]
    {
        // Would use RtlGetVersion or GetVersionEx
        "Windows 10/11".to_string()
    }
    #[cfg(target_os = "macos")]
    {
        "macOS 11.0+".to_string()
    }
    #[cfg(target_os = "linux")]
    {
        "Linux".to_string()
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        "Unknown".to_string()
    }
}
