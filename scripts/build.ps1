# Custom Browser - Build Script for Windows

param(
    [switch]$Release,
    [switch]$Clean,
    [switch]$Test
)

$projectRoot = Split-Path -Parent $PSScriptRoot
Set-Location $projectRoot

Write-Host "========================================" -ForegroundColor Cyan
Write-Host " Custom Browser - Build" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan

# Clean build if requested
if ($Clean) {
    Write-Host "Cleaning build artifacts..." -ForegroundColor Yellow
    Remove-Item -Recurse -Force build -ErrorAction SilentlyContinue
    cargo clean
}

# Create build directory
$buildDir = "$projectRoot\build"
New-Item -ItemType Directory -Force -Path $buildDir | Out-Null

# ============================================================
# Step 1: Build Rust crates
# ============================================================
Write-Host "[1/3] Building Rust crates..." -ForegroundColor Green
if ($Release) {
    cargo build --release
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Rust build failed!" -ForegroundColor Red
        exit 1
    }
} else {
    cargo build
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Rust build failed!" -ForegroundColor Red
        exit 1
    }
}
Write-Host "  Rust build OK" -ForegroundColor Green

# ============================================================
# Step 2: Run tests (if requested)
# ============================================================
if ($Test) {
    Write-Host "[2/3] Running tests..." -ForegroundColor Green
    cargo test
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Some tests failed!" -ForegroundColor Red
    } else {
        Write-Host "  All tests passed" -ForegroundColor Green
    }
} else {
    Write-Host "[2/3] Skipping tests (use -Test to run)" -ForegroundColor Gray
}

# ============================================================
# Step 3: CMake build (C++ Qt6 GUI)
# ============================================================
Write-Host "[3/3] Building C++ GUI..." -ForegroundColor Green
Set-Location $buildDir

if ($Release) {
    cmake .. -DCMAKE_BUILD_TYPE=Release -G "Ninja"
} else {
    cmake .. -DCMAKE_BUILD_TYPE=Debug -G "Ninja"
}

if ($LASTEXITCODE -ne 0) {
    Write-Host "CMake configuration failed!" -ForegroundColor Red
    Write-Host "Note: CMake build requires Qt6 and Corrosion. See scripts/setup.ps1" -ForegroundColor Yellow
    Set-Location $projectRoot
    exit 1
}

cmake --build . --parallel
if ($LASTEXITCODE -ne 0) {
    Write-Host "CMake build failed!" -ForegroundColor Red
    Set-Location $projectRoot
    exit 1
}

Set-Location $projectRoot

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host " Build Complete!" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
if ($Release) {
    Write-Host "Binary: build\Release\Browser.exe" -ForegroundColor White
} else {
    Write-Host "Binary: build\Debug\Browser.exe" -ForegroundColor White
}
Write-Host ""
