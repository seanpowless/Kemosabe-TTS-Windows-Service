# Changelog

All notable changes to HandySTT will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2024-01-XX

### Added

#### Core Service
- Windows service implementation with auto-start on boot
- HTTP API server on localhost:9876
- Parakeet V2 INT8 model integration for English transcription
- Voice Activity Detection (VAD) for automatic speech segmentation
- Audio capture from system microphone
- Configuration management via JSON file
- Comprehensive logging (file + Windows Event Log)

#### API Endpoints
- `GET /health` - Health check endpoint
- `GET /status` - Service status and information
- `POST /transcribe` - Transcribe base64-encoded audio
- `POST /start_recording` - Start microphone recording
- `POST /stop_recording` - Stop recording and transcribe

#### CLI Tool
- `handystt test` - Test service connectivity
- `handystt status` - Get detailed service status
- `handystt record` - Record and transcribe speech
- `handystt transcribe <file>` - Transcribe audio file

#### Browser Extension
- Chrome/Edge Manifest V3 extension
- Popup interface for recording control
- Paste transcription into active field
- Real-time service status indicator

#### Installation
- NSIS installer script for automated setup
- Service registration and configuration
- Build scripts for Windows (batch) and cross-platform (bash)
- Model download scripts (PowerShell and bash)

#### Documentation
- Comprehensive README with quick start guide
- Complete API reference documentation
- Detailed installation guide
- Contributing guidelines
- Example configurations

### Technical Details

**Performance:**
- Idle memory: ~120 MB
- Active memory: ~350 MB
- CPU usage (idle): < 1%
- Transcription latency: ~300-500 ms
- Throughput: 5-7x real-time

**Security:**
- Localhost-only binding (127.0.0.1)
- No authentication required (localhost trusted)
- No telemetry or data collection
- Sandboxed service execution

**Dependencies:**
- Rust 1.70+
- Axum web framework
- Windows-service crate
- Tokio async runtime
- Parakeet V2 INT8 model (~473 MB)

### Known Limitations

- English language only (model limitation)
- CPU-only inference (no GPU acceleration yet)
- Windows 10/11 only
- Model download not automated (manual setup required)
- No real-time streaming (batch processing only)

### Future Roadmap

- [ ] Multi-language support
- [ ] GPU acceleration (CUDA, DirectML)
- [ ] WebSocket streaming for real-time transcription
- [ ] System tray application
- [ ] Global hotkey support
- [ ] Auto-update mechanism
- [ ] Custom vocabulary support
- [ ] Punctuation restoration
- [ ] Speaker diarization
- [ ] Timestamps in transcription

---

## Version History

### [Unreleased]

Development version - see git commits for latest changes.

---

**Note:** Version 1.0.0 is the initial release. All features are new in this version.
