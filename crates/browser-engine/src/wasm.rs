// ============================================================
// WebAssembly (WASM) Integration Architecture
//
// Reserved interfaces for future WASM runtime integration.
// Design allows plugging in Wasmtime, WAMR, or other runtimes.
// WASI (WebAssembly System Interface) preview for sandboxed system access.
// SIMD instruction set support placeholder.
// ============================================================

/// WASM runtime backend type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WasmRuntime {
    /// Not yet integrated
    None,
    /// Wasmtime (Bytecode Alliance) - fast, secure, production-ready
    Wasmtime,
    /// WAMR (WebAssembly Micro Runtime) - lightweight, embedded
    Wamr,
    /// Wasmer - universal WASM runtime
    Wasmer,
    /// V8's built-in WASM (if using V8 JS engine)
    V8Wasm,
}

/// WASM module instance
pub struct WasmModule {
    /// Module ID
    pub id: u64,
    /// Raw WASM bytecode
    pub bytecode: Vec<u8>,
    /// Imported functions
    pub imports: Vec<WasmImport>,
    /// Exported functions
    pub exports: Vec<WasmExport>,
    /// Linear memory (shared with JS via ArrayBuffer)
    pub memory: Option<WasmMemory>,
    /// Compilation state
    pub compiled: bool,
}

/// A WASM import (function, memory, global, table)
#[derive(Debug, Clone)]
pub struct WasmImport {
    pub module: String,
    pub name: String,
    pub import_type: WasmImportType,
}

#[derive(Debug, Clone)]
pub enum WasmImportType {
    Function { params: Vec<WasmType>, results: Vec<WasmType> },
    Memory { min_pages: u32, max_pages: Option<u32> },
    Global { value_type: WasmType, mutable: bool },
    Table { element_type: WasmType, min_size: u32, max_size: Option<u32> },
}

/// A WASM export
#[derive(Debug, Clone)]
pub struct WasmExport {
    pub name: String,
    pub export_type: WasmExportType,
}

#[derive(Debug, Clone)]
pub enum WasmExportType {
    Function(u32), // Function index
    Memory(u32),   // Memory index
    Global(u32),   // Global index
}

/// WASM value types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WasmType {
    I32, I64, F32, F64,
    V128,     // SIMD 128-bit vector
    FuncRef,  // Function reference
    ExternRef, // External reference
}

/// WASM linear memory
#[derive(Debug, Clone)]
pub struct WasmMemory {
    pub initial_pages: u32,
    pub max_pages: Option<u32>,
    /// Shared buffer with JavaScript
    pub buffer: Option<Vec<u8>>,
}

/// WASI (WebAssembly System Interface) preview
pub struct WASIPreview {
    /// File system access (sandboxed)
    pub fs_enabled: bool,
    pub fs_root: Option<std::path::PathBuf>,
    /// Network access (sandboxed)
    pub network_enabled: bool,
    /// Allowed network hosts
    pub allowed_hosts: Vec<String>,
    /// Environment variables
    pub env_vars: std::collections::HashMap<String, String>,
    /// Command-line arguments
    pub args: Vec<String>,
    /// Random number generation
    pub random_enabled: bool,
    /// Clock access
    pub clock_enabled: bool,
}

impl WASIPreview {
    pub fn new() -> Self {
        WASIPreview {
            fs_enabled: false,
            fs_root: None,
            network_enabled: false,
            allowed_hosts: Vec::new(),
            env_vars: std::collections::HashMap::new(),
            args: Vec::new(),
            random_enabled: true,
            clock_enabled: true,
        }
    }
}

/// WASM SIMD support
#[derive(Debug, Clone, Copy)]
pub enum SIMDSupport {
    /// No SIMD
    None,
    /// SSE4.2 (x86-64)
    SSE42,
    /// AVX2 (x86-64)
    AVX2,
    /// NEON (ARM64)
    NEON,
    /// WASM SIMD 128-bit
    WasmSIMD128,
}

/// WASM Engine - reserved for future integration
pub struct WasmEngine {
    /// Selected runtime
    runtime: WasmRuntime,
    /// Loaded modules
    modules: Vec<WasmModule>,
    /// WASI configuration
    wasi: WASIPreview,
    /// SIMD support level
    simd: SIMDSupport,
    /// Whether WASM is enabled
    enabled: bool,
    next_id: u64,
}

impl WasmEngine {
    pub fn new() -> Self {
        WasmEngine {
            runtime: WasmRuntime::None,
            modules: Vec::new(),
            wasi: WASIPreview::new(),
            simd: SIMDSupport::None,
            enabled: false,
            next_id: 1,
        }
    }

    /// Check if WASM is supported (always true, but runtime not yet integrated)
    pub fn is_supported(&self) -> bool {
        true // Architecture supports WASM, runtime integration pending
    }

    /// Reserve a module ID for future compilation
    pub fn reserve_module(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// Detect best available SIMD support
    pub fn detect_simd() -> SIMDSupport {
        #[cfg(target_arch = "x86_64")]
        {
            if std::is_x86_feature_detected!("avx2") {
                return SIMDSupport::AVX2;
            }
            if std::is_x86_feature_detected!("sse4.2") {
                return SIMDSupport::SSE42;
            }
        }
        #[cfg(target_arch = "aarch64")]
        {
            if std::is_aarch64_feature_detected!("neon") {
                return SIMDSupport::NEON;
            }
        }
        SIMDSupport::None
    }

    /// Get runtime name for display
    pub fn runtime_name(&self) -> &str {
        match self.runtime {
            WasmRuntime::None => "Not integrated",
            WasmRuntime::Wasmtime => "Wasmtime",
            WasmRuntime::Wamr => "WAMR",
            WasmRuntime::Wasmer => "Wasmer",
            WasmRuntime::V8Wasm => "V8 (built-in)",
        }
    }
}

impl Default for WasmEngine {
    fn default() -> Self { Self::new() }
}

impl Default for WASIPreview {
    fn default() -> Self { Self::new() }
}
