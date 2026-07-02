#!/bin/bash
# Custom Browser - Packaging Script for Unix (macOS/Linux)
set -e

PROJECT_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUTPUT_DIR="${PROJECT_ROOT}/dist/CustomBrowser"

echo "========================================"
echo " Custom Browser - Package Builder"
echo "========================================"

# Step 1: Clean
echo "[1/5] Cleaning..."
rm -rf "$OUTPUT_DIR"
mkdir -p "$OUTPUT_DIR"

# Step 2: Build
echo "[2/5] Building Rust crates..."
cd "$PROJECT_ROOT"
cargo build --release

# Step 3: Copy binaries
echo "[3/5] Copying binaries..."
TARGET_DIR="target/release"
for proc in renderer-process network-process gpu-process; do
    if [ -f "$TARGET_DIR/$proc" ]; then
        cp "$TARGET_DIR/$proc" "$OUTPUT_DIR/"
        echo "  Copied: $proc"
    fi
done
if [ -f "$TARGET_DIR/libbrowser_engine.so" ]; then
    cp "$TARGET_DIR/libbrowser_engine.so" "$OUTPUT_DIR/"
elif [ -f "$TARGET_DIR/libbrowser_engine.dylib" ]; then
    cp "$TARGET_DIR/libbrowser_engine.dylib" "$OUTPUT_DIR/"
fi

# Step 4: Copy resources
echo "[4/5] Copying resources..."
cp -r resources "$OUTPUT_DIR/" 2>/dev/null || true
cp README.md LICENSE "$OUTPUT_DIR/" 2>/dev/null || true
mkdir -p "$OUTPUT_DIR/docs"
cp docs/NOTICE.txt docs/user/USER_GUIDE.md "$OUTPUT_DIR/docs/" 2>/dev/null || true

# Step 5: Create launcher
echo "[5/5] Creating launcher..."
cat > "$OUTPUT_DIR/start.sh" << 'EOF'
#!/bin/bash
echo "========================================"
echo " Custom Browser v0.1.0"
echo "========================================"
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
"$SCRIPT_DIR/renderer-process" &
"$SCRIPT_DIR/network-process" &
"$SCRIPT_DIR/gpu-process" &
echo "All services started."
echo "To build the GUI: cmake -B build && cmake --build build"
wait
EOF
chmod +x "$OUTPUT_DIR/start.sh"

echo ""
echo "========================================"
echo " Package created: $OUTPUT_DIR"
echo "========================================"
ls -la "$OUTPUT_DIR/"
