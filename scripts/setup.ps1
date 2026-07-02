# Custom Browser - Windows Environment Setup Script
# Run this script once to set up all development dependencies

Write-Host "========================================" -ForegroundColor Cyan
Write-Host " Custom Browser - Environment Setup" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check for administrator privileges (not required, but recommended)
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Host "Note: Not running as Administrator. Some installations may require elevation." -ForegroundColor Yellow
}

# ============================================================
# 1. Check/Install Rust
# ============================================================
Write-Host "[1/5] Checking Rust..." -ForegroundColor Green
if (Get-Command rustup -ErrorAction SilentlyContinue) {
    Write-Host "  Rust is already installed." -ForegroundColor Gray
    rustup update
    rustup default stable
} else {
    Write-Host "  Installing Rust..." -ForegroundColor Yellow
    Invoke-WebRequest -Uri https://win.rustup.rs/x86_64 -OutFile "$env:TEMP\rustup-init.exe"
    & "$env:TEMP\rustup-init.exe" -y --default-toolchain stable
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
}

# Verify Rust installation
rustc --version
cargo --version
Write-Host "  Rust OK" -ForegroundColor Green

# ============================================================
# 2. Check/Install CMake
# ============================================================
Write-Host "[2/5] Checking CMake..." -ForegroundColor Green
if (Get-Command cmake -ErrorAction SilentlyContinue) {
    $cmakeVersion = cmake --version | Select-Object -First 1
    Write-Host "  $cmakeVersion" -ForegroundColor Gray
} else {
    Write-Host "  Installing CMake via winget..." -ForegroundColor Yellow
    winget install Kitware.CMake --silent
    # Refresh PATH
    $env:PATH = [System.Environment]::GetEnvironmentVariable("Path", "Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path", "User")
}

# Verify CMake
cmake --version | Select-Object -First 1
Write-Host "  CMake OK" -ForegroundColor Green

# ============================================================
# 3. Check/Install Qt6 via vcpkg
# ============================================================
Write-Host "[3/5] Checking Qt6..." -ForegroundColor Green
$vcpkgPath = "$env:USERPROFILE\vcpkg"
if (-not (Test-Path $vcpkgPath)) {
    Write-Host "  Installing vcpkg..." -ForegroundColor Yellow
    git clone https://github.com/Microsoft/vcpkg.git $vcpkgPath
    & "$vcpkgPath\bootstrap-vcpkg.bat"
}

Write-Host "  Installing Qt6 via vcpkg (this may take a while)..." -ForegroundColor Yellow
& "$vcpkgPath\vcpkg.exe" install qt6[core,gui,widgets,network]:x64-windows
Write-Host "  Qt6 OK" -ForegroundColor Green

# ============================================================
# 4. Install Rust tools
# ============================================================
Write-Host "[4/5] Installing Rust tools..." -ForegroundColor Green
cargo install cbindgen
cargo install cargo-watch
Write-Host "  Rust tools OK" -ForegroundColor Green

# ============================================================
# 5. Verify and build
# ============================================================
Write-Host "[5/5] Verifying project..." -ForegroundColor Green
Set-Location $PSScriptRoot\..
cargo check 2>&1 | Select-Object -Last 5

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host " Setup Complete!" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "To build the project:" -ForegroundColor White
Write-Host "  cd d:\自制浏览器软件" -ForegroundColor Gray
Write-Host "  .\scripts\build.ps1" -ForegroundColor Gray
Write-Host ""
Write-Host "To run tests:" -ForegroundColor White
Write-Host "  cargo test" -ForegroundColor Gray
Write-Host ""
