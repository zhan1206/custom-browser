#!/bin/bash
# Custom Browser - Unix Environment Setup Script

set -e

echo "========================================"
echo " Custom Browser - Environment Setup"
echo "========================================"
echo ""

# 1. Check/Install Rust
echo "[1/4] Checking Rust..."
if command -v rustup &> /dev/null; then
    echo "  Rust is already installed."
    rustup update
    rustup default stable
else
    echo "  Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi
rustc --version
echo "  Rust OK"

# 2. Check/Install CMake
echo "[2/4] Checking CMake..."
if command -v cmake &> /dev/null; then
    echo "  CMake is already installed."
else
    echo "  Installing CMake..."
    if command -v apt-get &> /dev/null; then
        sudo apt-get install -y cmake ninja-build
    elif command -v brew &> /dev/null; then
        brew install cmake ninja
    else
        echo "  Please install CMake manually"
    fi
fi
cmake --version | head -1
echo "  CMake OK"

# 3. Check/Install Qt6
echo "[3/4] Checking Qt6..."
if command -v apt-get &> /dev/null; then
    sudo apt-get install -y qt6-base-dev libqt6widgets6
elif command -v brew &> /dev/null; then
    brew install qt@6
fi
echo "  Qt6 OK"

# 4. Install Rust tools
echo "[4/4] Installing Rust tools..."
cargo install cbindgen
echo "  Rust tools OK"

echo ""
echo "========================================"
echo " Setup Complete!"
echo "========================================"
echo ""
echo "To build: ./scripts/build.sh"
echo "To test:  cargo test"
