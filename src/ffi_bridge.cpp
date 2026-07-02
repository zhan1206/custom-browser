#include "ffi_bridge.h"

// The actual FFI functions are implemented in Rust (crates/browser-engine/src/ffi.rs)
// and exported via the static/dynamic library.
// 
// This file exists as a C++ compilation unit to satisfy the build system.
// The linker will resolve these symbols from the Rust-compiled library.

// If you need to add C++-side wrappers or helpers, add them here.
