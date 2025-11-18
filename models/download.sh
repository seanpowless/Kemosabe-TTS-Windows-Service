#!/bin/bash
# Download Parakeet V2 model for HandySTT

set -e

MODEL_NAME="parakeet-tdt-0.6b-v2-int8"
MODEL_DIR="$HOME/.handystt/models/$MODEL_NAME"

echo "HandySTT Model Download"
echo "======================="
echo ""
echo "Model: $MODEL_NAME"
echo "Destination: $MODEL_DIR"
echo ""

# Create model directory
mkdir -p "$MODEL_DIR"

# Note: This is a placeholder script
# In production, you would download from the actual model repository
# For example, from Hugging Face, NVIDIA NGC, or your own hosting

echo "Downloading model files..."
echo ""
echo "NOTE: This is a placeholder script."
echo "To use HandySTT with the Parakeet V2 model, you need to:"
echo ""
echo "1. Download the Parakeet TDT 0.6B V2 model from NVIDIA NGC or Hugging Face"
echo "   - Hugging Face: https://huggingface.co/nvidia/parakeet-tdt-0.6b"
echo "   - Or convert from PyTorch to ONNX format"
echo ""
echo "2. Convert to INT8 quantized ONNX for CPU optimization:"
echo "   - Use ONNX Runtime quantization tools"
echo "   - Target: INT8 precision"
echo ""
echo "3. Place model files in:"
echo "   Windows: C:\\ProgramData\\HandySTT\\models\\$MODEL_NAME\\"
echo "   Linux: ~/.handystt/models/$MODEL_NAME/"
echo ""
echo "Expected files:"
echo "  - model.onnx (or similar)"
echo "  - config.json"
echo "  - tokenizer files"
echo ""

# Example download (uncomment and modify when you have actual URLs):
# wget -O "$MODEL_DIR/model.onnx" "https://example.com/parakeet-v2-int8.onnx"
# wget -O "$MODEL_DIR/config.json" "https://example.com/config.json"

echo ""
echo "For mock/testing purposes, creating placeholder files..."
touch "$MODEL_DIR/.placeholder"
echo "{ \"model\": \"$MODEL_NAME\" }" > "$MODEL_DIR/config.json"

echo ""
echo "Done! (Placeholder created)"
echo ""
echo "Remember to download the actual model files before using the service."
