# HandySTT Installer

NSIS installer script for HandySTT Windows Service.

## Prerequisites

1. **NSIS (Nullsoft Scriptable Install System)**
   - Download from: https://nsis.sourceforge.io/
   - Install to default location (C:\Program Files (x86)\NSIS)

2. **EnVar Plugin** (for PATH management)
   - Download from: https://nsis.sourceforge.io/Environmental_Variables:_append,_prepend,_and_remove_entries
   - Extract to NSIS plugins directory

3. **Built binaries**
   - `target/release/handystt-service.exe`
   - `target/release/handystt.exe`

## Building the Installer

### Windows (Command Line)

```cmd
cd installer
"C:\Program Files (x86)\NSIS\makensis.exe" setup.nsi
```

### Windows (PowerShell)

```powershell
cd installer
& "C:\Program Files (x86)\NSIS\makensis.exe" setup.nsi
```

### Using Build Script

```cmd
build-installer.bat
```

This will create `HandySTT-Setup-1.0.0.exe` in the `installer` directory.

## Installer Features

- Installs HandySTT service to `C:\Program Files\HandySTT`
- Registers Windows service (auto-start on boot)
- Creates data directory in `%APPDATA%\HandySTT`
- Adds CLI tool to system PATH
- Creates Start Menu shortcuts
- Configurable uninstaller

## Installation Process

1. Run `HandySTT-Setup-1.0.0.exe`
2. Accept license agreement
3. Choose installation directory (default: C:\Program Files\HandySTT)
4. Installation will:
   - Copy service and CLI binaries
   - Register Windows service
   - Start the service
   - Add CLI to PATH
   - Create shortcuts

## Uninstallation

1. Use "Add or Remove Programs" in Windows Settings
2. Or run `uninstall.exe` from installation directory
3. Option to keep or remove data directory (models, logs, config)

## Manual Installation

If you prefer manual installation without the installer:

1. Build the project: `cargo build --release`
2. Copy `target/release/handystt-service.exe` to `C:\Program Files\HandySTT\`
3. Create data directory: `mkdir C:\ProgramData\HandySTT`
4. Register service:
   ```cmd
   sc create HandySTT binPath="C:\Program Files\HandySTT\handystt-service.exe" start=auto
   sc start HandySTT
   ```

## Model Download

The installer does not include the Parakeet V2 model (473 MB).

Download separately using:
```bash
cd models
./download.sh
```

Or manually download to:
```
C:\ProgramData\HandySTT\models\parakeet-tdt-0.6b-v2-int8\
```

## Troubleshooting

**Service won't start:**
- Check Windows Event Log (Event Viewer > Windows Logs > Application)
- Verify model is downloaded to correct location
- Check permissions on data directory

**Installer fails:**
- Run as Administrator
- Check NSIS is installed correctly
- Verify all build artifacts exist

**Service not auto-starting:**
- Check service configuration: `sc qc HandySTT`
- Verify service is set to automatic: `sc config HandySTT start=auto`
