#!/bin/bash
# Build script for HandySTT (cross-platform)

set -e

echo "HandySTT Build Script"
echo "===================="
echo ""

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "ERROR: Rust/Cargo not found. Please install Rust from https://rustup.rs/"
    exit 1
fi

echo "[1/4] Building service..."
cargo build --release

echo ""
echo "[2/4] Building CLI tool..."
cd cli
cargo build --release
cd ..

echo ""
echo "[3/4] Copying binaries..."
mkdir -p dist
if [[ "$OSTYPE" == "msys" || "$OSTYPE" == "win32" ]]; then
    cp target/release/handystt-service.exe dist/
    cp target/release/handystt.exe dist/
else
    cp target/release/handystt-service dist/
    cp target/release/handystt dist/
fi

echo ""
echo "[4/4] Build complete!"
echo ""
echo "Binaries location:"
if [[ "$OSTYPE" == "msys" || "$OSTYPE" == "win32" ]]; then
    echo "  - Service: dist/handystt-service.exe"
    echo "  - CLI:     dist/handystt.exe"
else
    echo "  - Service: dist/handystt-service"
    echo "  - CLI:     dist/handystt"
fi
echo ""
echo "Note: This service is designed for Windows."
echo "For testing on Linux/Mac, use standalone mode:"
echo "  ./dist/handystt-service standalone"
echo ""
