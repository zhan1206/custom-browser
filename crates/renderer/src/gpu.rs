// ============================================================
// GPU Module - Platform-specific GPU context management
//
// Abstracts DirectX (Windows), Metal (macOS), Vulkan/OpenGL (Linux)
// behind a unified interface for GPU-accelerated compositing.
// ============================================================

/// GPU backend type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GPUBackend {
    /// No GPU acceleration (software rendering)
    None,
    /// OpenGL (cross-platform)
    OpenGL,
    /// DirectX 11/12 (Windows)
    DirectX,
    /// Metal (macOS)
    Metal,
    /// Vulkan (cross-platform, modern)
    Vulkan,
}

/// GPU context for accelerated rendering
pub struct GPUContext {
    backend: GPUBackend,
    initialized: bool,
    /// Maximum texture size supported
    max_texture_size: u32,
    /// Available GPU memory (bytes)
    available_memory: u64,
}

impl GPUContext {
    pub fn new() -> Self {
        GPUContext {
            backend: GPUBackend::None,
            initialized: false,
            max_texture_size: 4096,
            available_memory: 0,
        }
    }

    /// Initialize the GPU context for the current platform
    pub fn init(&mut self) -> Result<(), String> {
        // Auto-detect best available backend
        #[cfg(target_os = "windows")]
        {
            self.backend = GPUBackend::DirectX;
        }
        #[cfg(target_os = "macos")]
        {
            self.backend = GPUBackend::Metal;
        }
        #[cfg(target_os = "linux")]
        {
            self.backend = GPUBackend::Vulkan;
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        {
            self.backend = GPUBackend::OpenGL;
        }

        // TODO: Initialize actual GPU API
        // - Windows: Create D3D11 device and swap chain
        // - macOS: Create MTLDevice and command queue
        // - Linux: Create Vulkan instance and device

        self.initialized = true;
        Ok(())
    }

    /// Create a GPU texture from pixel data
    pub fn create_texture(&self, width: u32, height: u32, data: &[u8]) -> Result<u32, String> {
        if !self.initialized {
            return Err("GPU not initialized".to_string());
        }
        // TODO: Upload texture to GPU
        Ok(0) // Texture ID
    }

    /// Destroy a GPU texture
    pub fn destroy_texture(&self, _texture_id: u32) {
        // TODO: Release GPU texture
    }

    /// Get the current backend
    pub fn backend(&self) -> GPUBackend {
        self.backend
    }

    /// Check if GPU is available
    pub fn is_available(&self) -> bool {
        self.initialized && self.backend != GPUBackend::None
    }

    /// Get backend name for display
    pub fn backend_name(&self) -> &str {
        match self.backend {
            GPUBackend::None => "Software",
            GPUBackend::OpenGL => "OpenGL",
            GPUBackend::DirectX => "DirectX",
            GPUBackend::Metal => "Metal",
            GPUBackend::Vulkan => "Vulkan",
        }
    }
}

impl Default for GPUContext {
    fn default() -> Self {
        Self::new()
    }
}
