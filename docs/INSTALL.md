# HandySTT Installation Guide

Complete installation guide for HandySTT Speech-to-Text Service.

## Table of Contents

1. [System Requirements](#system-requirements)
2. [Quick Install (Recommended)](#quick-install-recommended)
3. [Manual Installation](#manual-installation)
4. [Model Setup](#model-setup)
5. [Service Configuration](#service-configuration)
6. [Verification](#verification)
7. [Troubleshooting](#troubleshooting)
8. [Uninstallation](#uninstallation)

## System Requirements

### Minimum Requirements

- **Operating System:** Windows 10 (64-bit) or Windows 11
- **RAM:** 4 GB
- **Storage:** 1 GB free space (500 MB for model, 500 MB for application)
- **CPU:** Dual-core processor, 2.0 GHz or faster
- **Microphone:** Any Windows-compatible microphone (for recording features)
- **Permissions:** Administrator access for installation

### Recommended Requirements

- **RAM:** 8 GB or more
- **CPU:** Quad-core processor, 2.5 GHz or faster
- **Storage:** SSD for faster model loading
- **Microphone:** USB microphone or built-in laptop mic

### Software Dependencies

All dependencies are bundled with the installer. No additional software required.

## Quick Install (Recommended)

### Step 1: Download Installer

Download the latest installer:
- [HandySTT-Setup-1.0.0.exe](https://github.com/handystt/handystt/releases/latest)

### Step 2: Run Installer

1. Double-click `HandySTT-Setup-1.0.0.exe`
2. Click "Yes" if prompted by User Account Control (UAC)
3. Follow the installation wizard:
   - Accept license agreement
   - Choose installation directory (default: `C:\Program Files\HandySTT`)
   - Click "Install"
4. Wait for installation to complete (~2-3 minutes)
5. Click "Finish"

### Step 3: Download Model

The installer does not include the model file (473 MB). Download it separately:

**Option A: PowerShell Script (Automated)**
```powershell
cd "C:\Program Files\HandySTT\models"
.\download.ps1
```

**Option B: Manual Download**
1. Download Parakeet V2 INT8 model
2. Extract to `C:\ProgramData\HandySTT\models\parakeet-tdt-0.6b-v2-int8\`

See [Model Setup](#model-setup) for details.

### Step 4: Verify Installation

Open Command Prompt or PowerShell:

```bash
# Test service connectivity
handystt test

# Check service status
handystt status
```

Expected output:
```
Testing connection to http://localhost:9876 ... OK
Service is running and healthy.
```

**Done!** HandySTT is now installed and running.

## Manual Installation

If you prefer to install manually or the installer doesn't work:

### Step 1: Build from Source

**Prerequisites:**
- [Rust](https://rustup.rs/) (latest stable)
- Windows 10/11 SDK
- Visual Studio Build Tools (for linking)

**Build:**

```bash
# Clone repository
git clone https://github.com/handystt/handystt.git
cd handystt

# Build service
cargo build --release

# Build CLI
cd cli
cargo build --release
cd ..
```

Binaries will be in:
- `target/release/handystt-service.exe`
- `target/release/handystt.exe`

### Step 2: Install Binaries

```bash
# Create installation directory
mkdir "C:\Program Files\HandySTT"

# Copy binaries (as Administrator)
copy target\release\handystt-service.exe "C:\Program Files\HandySTT\"
copy target\release\handystt.exe "C:\Program Files\HandySTT\"
```

### Step 3: Create Data Directories

```bash
# Create data directories
mkdir "C:\ProgramData\HandySTT"
mkdir "C:\ProgramData\HandySTT\models"
mkdir "C:\ProgramData\HandySTT\logs"

# Copy default config
copy config.example.json "C:\ProgramData\HandySTT\config.json"
```

### Step 4: Register Windows Service

Open **Command Prompt as Administrator**:

```bash
# Register service
sc create HandySTT binPath="C:\Program Files\HandySTT\handystt-service.exe" start=auto DisplayName="HandySTT Speech Service"

# Set service to auto-start
sc config HandySTT start=auto

# Start service
sc start HandySTT
```

### Step 5: Add to PATH (Optional)

Add `C:\Program Files\HandySTT` to your PATH:

1. Open System Properties (Win + Pause/Break)
2. Click "Advanced system settings"
3. Click "Environment Variables"
4. Under "System variables", select "Path"
5. Click "Edit"
6. Click "New"
7. Add `C:\Program Files\HandySTT`
8. Click "OK" to save

Or use PowerShell:

```powershell
[Environment]::SetEnvironmentVariable(
    "Path",
    [Environment]::GetEnvironmentVariable("Path", "Machine") + ";C:\Program Files\HandySTT",
    "Machine"
)
```

### Step 6: Download Model

See [Model Setup](#model-setup) below.

## Model Setup

HandySTT requires the Parakeet TDT 0.6B V2 model, INT8 quantized for CPU efficiency.

### Option 1: Automated Download (Placeholder)

```powershell
cd "C:\ProgramData\HandySTT\models"
.\download.ps1
```

**Note:** The download script is currently a placeholder. Follow Option 2 for actual model setup.

### Option 2: Manual Setup

#### Step 1: Download Base Model

Download Parakeet V2 from Hugging Face:

```bash
git lfs install
git clone https://huggingface.co/nvidia/parakeet-tdt-0.6b
```

Or download from: https://huggingface.co/nvidia/parakeet-tdt-0.6b/tree/main

#### Step 2: Convert to ONNX

Install required tools:

```bash
pip install onnx onnxruntime torch transformers
```

Convert PyTorch model to ONNX:

```python
# convert_to_onnx.py
import torch
from transformers import AutoModel

model = AutoModel.from_pretrained("nvidia/parakeet-tdt-0.6b")
dummy_input = torch.randn(1, 16000)  # 1 second of audio at 16kHz

torch.onnx.export(
    model,
    dummy_input,
    "parakeet-v2.onnx",
    input_names=["audio"],
    output_names=["logits"],
    dynamic_axes={"audio": {1: "length"}}
)
```

#### Step 3: Quantize to INT8

Use ONNX Runtime quantization:

```python
# quantize_model.py
from onnxruntime.quantization import quantize_dynamic, QuantType

quantize_dynamic(
    "parakeet-v2.onnx",
    "parakeet-v2-int8.onnx",
    weight_type=QuantType.QUInt8
)
```

#### Step 4: Install Model

```bash
# Create model directory
mkdir "C:\ProgramData\HandySTT\models\parakeet-tdt-0.6b-v2-int8"

# Copy model files
copy parakeet-v2-int8.onnx "C:\ProgramData\HandySTT\models\parakeet-tdt-0.6b-v2-int8\model.onnx"
copy config.json "C:\ProgramData\HandySTT\models\parakeet-tdt-0.6b-v2-int8\"
```

### Option 3: Alternative Models

For testing or development, you can use other ONNX speech recognition models:

- Whisper (OpenAI) - Convert to ONNX
- Wav2Vec2 (Facebook) - Convert to ONNX
- Vosk models - Various sizes available

Update `config.json` to point to your model path.

## Service Configuration

Configuration file: `C:\ProgramData\HandySTT\config.json`

### Default Configuration

```json
{
  "server": {
    "host": "127.0.0.1",
    "port": 9876,
    "enable_cors": false,
    "max_concurrent_requests": 4
  },
  "model": {
    "name": "parakeet-v2-int8",
    "path": "C:\\ProgramData\\HandySTT\\models\\parakeet-tdt-0.6b-v2-int8",
    "load_on_startup": true
  },
  "audio": {
    "sample_rate": 16000,
    "channels": 1,
    "device": "default",
    "vad_threshold": 0.5,
    "silence_duration_ms": 1500
  },
  "logging": {
    "level": "info",
    "log_to_file": true,
    "log_file": "C:\\ProgramData\\HandySTT\\logs\\handystt.log",
    "log_to_event_log": true
  }
}
```

### Configuration Options

#### Server Settings

- `host` - Listen address (keep as "127.0.0.1" for localhost only)
- `port` - HTTP server port (default: 9876)
- `enable_cors` - Enable CORS (default: false)
- `max_concurrent_requests` - Max simultaneous transcriptions (default: 4)

#### Model Settings

- `name` - Model identifier
- `path` - Full path to model directory
- `load_on_startup` - Load model when service starts (default: true)

#### Audio Settings

- `sample_rate` - Audio sample rate in Hz (default: 16000)
- `channels` - Audio channels (1 = mono, 2 = stereo)
- `device` - Audio input device ("default" or device name)
- `vad_threshold` - Voice activity threshold 0.0-1.0 (default: 0.5)
- `silence_duration_ms` - Silence before stopping (default: 1500)

#### Logging Settings

- `level` - Log level: "trace", "debug", "info", "warn", "error"
- `log_to_file` - Write logs to file (default: true)
- `log_file` - Log file path
- `log_to_event_log` - Write to Windows Event Log (default: true)

### Applying Configuration Changes

After editing config.json:

```bash
# Restart service to apply changes
sc stop HandySTT
sc start HandySTT
```

## Verification

### 1. Check Service Status

```bash
# Windows Service status
sc query HandySTT

# Expected output:
# SERVICE_NAME: HandySTT
# STATE: 4 RUNNING
```

### 2. Test HTTP API

```bash
# Health check
curl http://localhost:9876/health

# Expected: {"healthy":true}
```

### 3. Check Service Status

```bash
handystt status
```

Expected output:
```
HandySTT Service Status
=======================

  Status:              ready
  Version:             1.0.0
  Model Loaded:        Yes
  Model Name:          parakeet-v2-int8
  Audio Device:        Default Microphone
  Uptime:              5m 30s
```

### 4. Test Recording

```bash
handystt record
```

Speak when prompted, press Enter to stop.

### 5. Check Logs

View logs:

```bash
type "C:\ProgramData\HandySTT\logs\handystt.log"
```

Or using PowerShell:

```powershell
Get-Content "C:\ProgramData\HandySTT\logs\handystt.log" -Tail 50
```

## Troubleshooting

### Service Won't Start

**Check if port is already in use:**

```bash
netstat -ano | findstr :9876
```

If port is in use, change it in config.json.

**Check Windows Event Log:**

1. Open Event Viewer (eventvwr.msc)
2. Navigate to: Windows Logs → Application
3. Filter for source "HandySTT"

**Verify binaries exist:**

```bash
dir "C:\Program Files\HandySTT"
```

Should show:
- handystt-service.exe
- handystt.exe

### Model Not Loading

**Check model path:**

```bash
dir "C:\ProgramData\HandySTT\models\parakeet-tdt-0.6b-v2-int8"
```

Model files should be present.

**Check config.json:**

Verify `model.path` points to correct directory.

**Check logs:**

```bash
type "C:\ProgramData\HandySTT\logs\handystt.log" | findstr /i "model"
```

### CLI Not Working

**Verify CLI is in PATH:**

```bash
where handystt
```

Should output: `C:\Program Files\HandySTT\handystt.exe`

If not found, re-add to PATH or use full path:

```bash
"C:\Program Files\HandySTT\handystt.exe" status
```

### Permission Errors

Run Command Prompt as Administrator:

1. Search for "cmd" in Start Menu
2. Right-click "Command Prompt"
3. Select "Run as administrator"

## Uninstallation

### Using Add/Remove Programs

1. Open Settings → Apps → Apps & features
2. Search for "HandySTT"
3. Click "Uninstall"
4. Follow prompts
5. Choose whether to keep or remove data

### Manual Uninstallation

**Stop and remove service:**

```bash
# Stop service
sc stop HandySTT

# Delete service
sc delete HandySTT
```

**Remove files:**

```bash
# Remove binaries
rmdir /s /q "C:\Program Files\HandySTT"

# Remove data (optional - contains models and logs)
rmdir /s /q "C:\ProgramData\HandySTT"
```

**Remove from PATH:**

1. Open Environment Variables
2. Edit System PATH
3. Remove `C:\Program Files\HandySTT`
4. Save

**Remove registry entries:**

```bash
reg delete "HKLM\Software\HandySTT" /f
reg delete "HKLM\Software\Microsoft\Windows\CurrentVersion\Uninstall\HandySTT" /f
```

## Next Steps

After installation:

1. **Install Browser Extension** - See `browser-extension/README.md`
2. **Read API Docs** - See `docs/API.md`
3. **Configure Settings** - Edit `C:\ProgramData\HandySTT\config.json`
4. **Integrate with Apps** - Use HTTP API in your applications

## Support

- 📖 Documentation: https://github.com/handystt/handystt
- 🐛 Issues: https://github.com/handystt/handystt/issues
- 💬 Discussions: https://github.com/handystt/handystt/discussions
