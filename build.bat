@echo off
REM Build script for HandySTT Windows Service

echo HandySTT Build Script
echo ====================
echo.

REM Check if Rust is installed
where cargo >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    echo ERROR: Rust/Cargo not found. Please install Rust from https://rustup.rs/
    exit /b 1
)

echo [1/4] Building service...
cargo build --release
if %ERRORLEVEL% NEQ 0 (
    echo ERROR: Service build failed
    exit /b 1
)

echo.
echo [2/4] Building CLI tool...
cd cli
cargo build --release
if %ERRORLEVEL% NEQ 0 (
    echo ERROR: CLI build failed
    exit /b 1
)
cd ..

echo.
echo [3/4] Copying binaries...
if not exist "dist\" mkdir dist
copy /Y target\release\handystt-service.exe dist\
copy /Y target\release\handystt.exe dist\

echo.
echo [4/4] Build complete!
echo.
echo Binaries location:
echo   - Service: dist\handystt-service.exe
echo   - CLI:     dist\handystt.exe
echo.
echo To install the service:
echo   1. Copy dist\handystt-service.exe to C:\Program Files\HandySTT\
echo   2. Run: sc create HandySTT binPath="C:\Program Files\HandySTT\handystt-service.exe"
echo   3. Run: sc start HandySTT
echo.
echo Or use the installer:
echo   cd installer
echo   "C:\Program Files (x86)\NSIS\makensis.exe" setup.nsi
echo.

pause
