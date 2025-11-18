# HandySTT Browser Extension

Chrome/Edge extension for HandySTT speech-to-text service.

## Installation

### Developer Mode (Chrome/Edge)

1. Open Chrome/Edge and navigate to `chrome://extensions/` or `edge://extensions/`
2. Enable "Developer mode" (toggle in top right)
3. Click "Load unpacked"
4. Select the `browser-extension` directory

### Usage

1. Ensure HandySTT service is running (check with `handystt test`)
2. Click the HandySTT extension icon in the toolbar
3. Click "Start Recording" to begin capturing audio
4. Speak your text
5. Click "Stop Recording" to transcribe
6. Click "Paste Last" to insert the transcription into the active field

## Features

- Start/stop recording from browser
- Real-time status indicator
- Paste transcription into any input field
- Minimal, clean interface
- Low memory footprint

## Troubleshooting

**"Service Offline" message:**
- Ensure HandySTT service is running
- Check service status: `handystt status`
- Verify service URL: http://localhost:9876

**Paste not working:**
- Click on the input field before clicking "Paste Last"
- For some websites, the extension will copy to clipboard instead
- Use Ctrl+V to paste from clipboard

## Permissions

- `activeTab`: Required to paste text into active tab
- `scripting`: Required to execute paste script
- `http://localhost:9876/*`: Required to communicate with HandySTT service
