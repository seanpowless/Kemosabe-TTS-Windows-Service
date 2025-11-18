# Download Parakeet V2 model for HandySTT (Windows PowerShell)

$ErrorActionPreference = "Stop"

$MODEL_NAME = "parakeet-tdt-0.6b-v2-int8"
$MODEL_DIR = "C:\ProgramData\HandySTT\models\$MODEL_NAME"

Write-Host "HandySTT Model Download" -ForegroundColor Cyan
Write-Host "=======================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Model: $MODEL_NAME"
Write-Host "Destination: $MODEL_DIR"
Write-Host ""

# Create model directory
New-Item -ItemType Directory -Force -Path $MODEL_DIR | Out-Null

# Note: This is a placeholder script
Write-Host "NOTE: This is a placeholder script." -ForegroundColor Yellow
Write-Host "To use HandySTT with the Parakeet V2 model, you need to:" -ForegroundColor Yellow
Write-Host ""
Write-Host "1. Download the Parakeet TDT 0.6B V2 model from NVIDIA NGC or Hugging Face"
Write-Host "   - Hugging Face: https://huggingface.co/nvidia/parakeet-tdt-0.6b"
Write-Host "   - Or convert from PyTorch to ONNX format"
Write-Host ""
Write-Host "2. Convert to INT8 quantized ONNX for CPU optimization:"
Write-Host "   - Use ONNX Runtime quantization tools"
Write-Host "   - Target: INT8 precision"
Write-Host ""
Write-Host "3. Place model files in: $MODEL_DIR"
Write-Host ""
Write-Host "Expected files:"
Write-Host "  - model.onnx (or similar)"
Write-Host "  - config.json"
Write-Host "  - tokenizer files"
Write-Host ""

# Example download (uncomment and modify when you have actual URLs):
# Invoke-WebRequest -Uri "https://example.com/parakeet-v2-int8.onnx" -OutFile "$MODEL_DIR\model.onnx"
# Invoke-WebRequest -Uri "https://example.com/config.json" -OutFile "$MODEL_DIR\config.json"

Write-Host "For mock/testing purposes, creating placeholder files..." -ForegroundColor Yellow
"" | Out-File "$MODEL_DIR\.placeholder"
"{ `"model`": `"$MODEL_NAME`" }" | Out-File "$MODEL_DIR\config.json"

Write-Host ""
Write-Host "Done! (Placeholder created)" -ForegroundColor Green
Write-Host ""
Write-Host "Remember to download the actual model files before using the service." -ForegroundColor Yellow
