# Custom Browser - Packaging Script for Windows
# Creates a standalone distributable package

param(
    [switch]$Release = $true,
    [string]$OutputDir = ".\dist\CustomBrowser"
)

$ErrorActionPreference = "Stop"
$projectRoot = Split-Path -Parent $PSScriptRoot
Set-Location $projectRoot

Write-Host "========================================" -ForegroundColor Cyan
Write-Host " Custom Browser - Package Builder" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Step 1: Clean previous build
Write-Host "[1/6] Cleaning previous build..." -ForegroundColor Green
Remove-Item -Recurse -Force $OutputDir -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $OutputDir | Out-Null

# Step 2: Build Rust crates
Write-Host "[2/6] Building Rust crates..." -ForegroundColor Green
if ($Release) {
    cargo build --release 2>&1 | Select-Object -Last 3
    $rustTarget = "release"
} else {
    cargo build 2>&1 | Select-Object -Last 3
    $rustTarget = "debug"
}
if ($LASTEXITCODE -ne 0) {
    Write-Host "ERROR: Rust build failed!" -ForegroundColor Red
    exit 1
}
Write-Host "  Rust build OK" -ForegroundColor Green

# Step 3: Copy Rust binaries
Write-Host "[3/6] Copying binaries..." -ForegroundColor Green
$targetDir = "target\$rustTarget"

# Copy browser engine library
$libExt = if ($IsWindows) { ".dll" } else { ".so" }
$libName = "browser_engine$libExt"
if (Test-Path "$targetDir\$libName") {
    Copy-Item "$targetDir\$libName" "$OutputDir\" -Force
}

# Copy process executables
$processes = @("renderer-process", "network-process", "gpu-process")
$exeExt = if ($IsWindows) { ".exe" } else { "" }
foreach ($proc in $processes) {
    $procPath = "$targetDir\$proc$exeExt"
    if (Test-Path $procPath) {
        Copy-Item $procPath "$OutputDir\" -Force
        Write-Host "  Copied: $proc$exeExt"
    } else {
        Write-Host "  WARNING: $proc$exeExt not found" -ForegroundColor Yellow
    }
}

# Step 4: Copy resources
Write-Host "[4/6] Copying resources..." -ForegroundColor Green
if (Test-Path "resources") {
    Copy-Item "resources\*" "$OutputDir\resources\" -Recurse -Force
}

# Step 5: Copy documentation
Write-Host "[5/6] Copying documentation..." -ForegroundColor Green
$docs = @("README.md", "LICENSE")
foreach ($doc in $docs) {
    if (Test-Path $doc) {
        Copy-Item $doc "$OutputDir\" -Force
    }
}
New-Item -ItemType Directory -Force -Path "$OutputDir\docs" | Out-Null
Copy-Item "docs\NOTICE.txt" "$OutputDir\docs\" -Force -ErrorAction SilentlyContinue
Copy-Item "docs\user\USER_GUIDE.md" "$OutputDir\docs\" -Force -ErrorAction SilentlyContinue

# Step 6: Create launcher script
Write-Host "[6/6] Creating launcher..." -ForegroundColor Green
$launcherContent = @'
@echo off
echo ========================================
echo  Custom Browser v0.1.0
echo ========================================
echo.
echo Starting browser...
echo.
start "" "%~dp0renderer-process.exe"
start "" "%~dp0network-process.exe"
start "" "%~dp0gpu-process.exe"
echo All services started.
echo.
echo To use the browser GUI, build with Qt6:
echo   cmake -B build && cmake --build build
echo   build\Debug\Browser.exe
pause
'@
$launcherContent | Out-File -FilePath "$OutputDir\start.bat" -Encoding ASCII

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host " Package created successfully!" -ForegroundColor Cyan
Write-Host " Location: $OutputDir" -ForegroundColor White
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Contents:"
Get-ChildItem $OutputDir -Recurse | ForEach-Object {
    $relative = $_.FullName.Replace($OutputDir, "").TrimStart("\")
    if (-not $_.PSIsContainer) {
        Write-Host "  $relative" -ForegroundColor Gray
    }
}
