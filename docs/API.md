# HandySTT API Reference

Complete HTTP API reference for HandySTT Speech-to-Text Service.

## Base URL

```
http://localhost:9876
```

**Note:** Service only listens on localhost for security. Never exposed on network.

## Authentication

None required. Service is localhost-only and requires no authentication.

## Content Type

All requests and responses use `application/json` unless otherwise specified.

## Endpoints

### Health Check

#### GET /health

Simple health check endpoint for monitoring.

**Request:**
```http
GET /health HTTP/1.1
Host: localhost:9876
```

**Response:**
```json
{
  "healthy": true
}
```

**Status Codes:**
- `200 OK` - Service is healthy
- `503 Service Unavailable` - Service is not healthy

**Example:**
```bash
curl http://localhost:9876/health
```

---

### Service Status

#### GET /status

Get detailed service status including model info, uptime, and configuration.

**Request:**
```http
GET /status HTTP/1.1
Host: localhost:9876
```

**Response:**
```json
{
  "status": "ready",
  "model_loaded": true,
  "model_name": "parakeet-v2-int8",
  "audio_device": "Microphone (Realtek High Definition Audio)",
  "version": "1.0.0",
  "uptime_seconds": 3600
}
```

**Response Fields:**
- `status` (string) - Service state: "ready", "loading", "error"
- `model_loaded` (boolean) - Whether transcription model is loaded
- `model_name` (string) - Name of loaded model
- `audio_device` (string) - Default audio input device
- `version` (string) - Service version
- `uptime_seconds` (number) - Seconds since service started

**Status Values:**
- `ready` - Service is ready to transcribe
- `loading` - Service is loading model
- `error` - Service encountered an error

**Status Codes:**
- `200 OK` - Status retrieved successfully

**Example:**
```bash
curl http://localhost:9876/status
```

```python
import requests

response = requests.get('http://localhost:9876/status')
status = response.json()
print(f"Service is {status['status']}")
```

---

### Transcribe Audio

#### POST /transcribe

Transcribe audio data to text.

**Request:**
```http
POST /transcribe HTTP/1.1
Host: localhost:9876
Content-Type: application/json

{
  "command": "transcribe_audio",
  "audio": "UklGRiQAAABXQVZFZm10IBAAAA...",
  "format": "wav",
  "sample_rate": 16000
}
```

**Request Fields:**
- `command` (string, required) - Must be "transcribe_audio"
- `audio` (string, required) - Base64-encoded audio data
- `format` (string, optional) - Audio format: "wav", "mp3" (default: "wav")
- `sample_rate` (number, optional) - Sample rate in Hz (default: 16000)

**Audio Requirements:**
- Format: WAV (PCM), MP3
- Sample rate: 16kHz recommended (will be resampled if different)
- Channels: Mono or stereo (stereo will be converted to mono)
- Max duration: 60 seconds recommended
- Max size: 10 MB

**Response (Success):**
```json
{
  "status": "success",
  "text": "this is the transcribed text",
  "processing_time_ms": 234,
  "model": "parakeet-v2-int8"
}
```

**Response Fields:**
- `status` (string) - "success"
- `text` (string) - Transcribed text
- `processing_time_ms` (number) - Processing time in milliseconds
- `model` (string) - Model used for transcription

**Response (Error):**
```json
{
  "status": "error",
  "error": "Failed to decode audio: Invalid WAV header",
  "code": "DECODE_ERROR"
}
```

**Error Codes:**
- `MISSING_AUDIO` - No audio data provided
- `INVALID_BASE64` - Audio is not valid base64
- `DECODE_ERROR` - Failed to decode audio file
- `TRANSCRIPTION_ERROR` - Model inference failed
- `UNKNOWN_COMMAND` - Invalid command value

**Status Codes:**
- `200 OK` - Transcription successful
- `400 Bad Request` - Invalid request (missing audio, bad format, etc.)
- `500 Internal Server Error` - Transcription failed

**Example (curl):**
```bash
# Transcribe a WAV file
base64_audio=$(base64 -w 0 audio.wav)
curl -X POST http://localhost:9876/transcribe \
  -H "Content-Type: application/json" \
  -d "{\"command\":\"transcribe_audio\",\"audio\":\"$base64_audio\",\"format\":\"wav\"}"
```

**Example (Python):**
```python
import requests
import base64

# Read and encode audio file
with open('audio.wav', 'rb') as f:
    audio_data = base64.b64encode(f.read()).decode('utf-8')

# Send transcription request
response = requests.post('http://localhost:9876/transcribe', json={
    'command': 'transcribe_audio',
    'audio': audio_data,
    'format': 'wav'
})

result = response.json()
if result['status'] == 'success':
    print(f"Transcription: {result['text']}")
    print(f"Processed in {result['processing_time_ms']} ms")
else:
    print(f"Error: {result['error']}")
```

**Example (JavaScript):**
```javascript
async function transcribeAudio(audioBlob) {
  // Convert blob to base64
  const reader = new FileReader();
  const base64Audio = await new Promise((resolve) => {
    reader.onloadend = () => resolve(reader.result.split(',')[1]);
    reader.readAsDataURL(audioBlob);
  });

  // Send request
  const response = await fetch('http://localhost:9876/transcribe', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      command: 'transcribe_audio',
      audio: base64Audio,
      format: 'wav'
    })
  });

  const result = await response.json();
  return result.text;
}
```

---

### Start Recording

#### POST /start_recording

Start recording audio from default microphone. Uses Voice Activity Detection (VAD) to automatically detect speech.

**Request:**
```http
POST /start_recording HTTP/1.1
Host: localhost:9876
```

**Response (Success):**
```json
{
  "status": "recording",
  "session_id": "550e8400-e29b-41d4-a716-446655440000"
}
```

**Response Fields:**
- `status` (string) - "recording"
- `session_id` (string) - UUID for this recording session

**Response (Error):**
```json
{
  "status": "error",
  "error": "No audio device detected",
  "code": "NO_AUDIO_DEVICE"
}
```

**Error Codes:**
- `NO_AUDIO_DEVICE` - No microphone available
- `RECORDING_START_ERROR` - Failed to start audio capture

**Status Codes:**
- `200 OK` - Recording started
- `500 Internal Server Error` - Failed to start recording

**Example:**
```bash
curl -X POST http://localhost:9876/start_recording
```

```python
import requests

response = requests.post('http://localhost:9876/start_recording')
session = response.json()
session_id = session['session_id']
print(f"Recording... Session ID: {session_id}")
```

---

### Stop Recording

#### POST /stop_recording

Stop recording and transcribe captured audio.

**Request:**
```http
POST /stop_recording HTTP/1.1
Host: localhost:9876
Content-Type: application/json

{
  "session_id": "550e8400-e29b-41d4-a716-446655440000"
}
```

**Request Fields:**
- `session_id` (string, required) - Session ID from /start_recording

**Response (Success):**
```json
{
  "status": "success",
  "text": "this is what i said during recording",
  "processing_time_ms": 456
}
```

**Response Fields:**
- `status` (string) - "success"
- `text` (string) - Transcribed speech
- `processing_time_ms` (number) - Processing time in milliseconds

**Response (Error):**
```json
{
  "status": "error",
  "error": "Session not found",
  "code": "SESSION_NOT_FOUND"
}
```

**Error Codes:**
- `SESSION_NOT_FOUND` - Invalid session_id
- `RECORDING_STOP_ERROR` - Failed to stop recording
- `TRANSCRIPTION_ERROR` - Failed to transcribe audio

**Status Codes:**
- `200 OK` - Recording stopped and transcribed
- `404 Not Found` - Session ID not found
- `500 Internal Server Error` - Failed to stop or transcribe

**Example:**
```bash
# Complete recording flow
session_id=$(curl -X POST http://localhost:9876/start_recording | jq -r '.session_id')
echo "Recording... Press Enter to stop"
read
curl -X POST http://localhost:9876/stop_recording \
  -H "Content-Type: application/json" \
  -d "{\"session_id\":\"$session_id\"}"
```

```python
import requests
import time

# Start recording
response = requests.post('http://localhost:9876/start_recording')
session_id = response.json()['session_id']

print("Recording... (5 seconds)")
time.sleep(5)

# Stop recording
response = requests.post('http://localhost:9876/stop_recording', json={
    'session_id': session_id
})

result = response.json()
print(f"Transcription: {result['text']}")
```

---

## Error Handling

All errors follow this format:

```json
{
  "status": "error",
  "error": "Human-readable error message",
  "code": "ERROR_CODE"
}
```

### Common Error Codes

| Code | Description | Status Code |
|------|-------------|-------------|
| `MISSING_AUDIO` | No audio data in request | 400 |
| `INVALID_BASE64` | Audio is not valid base64 | 400 |
| `DECODE_ERROR` | Failed to decode audio | 400 |
| `UNKNOWN_COMMAND` | Invalid command | 400 |
| `SESSION_NOT_FOUND` | Recording session not found | 404 |
| `NO_AUDIO_DEVICE` | No microphone available | 500 |
| `RECORDING_START_ERROR` | Failed to start recording | 500 |
| `RECORDING_STOP_ERROR` | Failed to stop recording | 500 |
| `TRANSCRIPTION_ERROR` | Model inference failed | 500 |

## Rate Limiting

No rate limiting by default. Service processes requests sequentially based on `max_concurrent_requests` config (default: 4).

## CORS

CORS is disabled by default (localhost only). Can be enabled in `config.json`:

```json
{
  "server": {
    "enable_cors": true
  }
}
```

## WebSocket (Future)

Real-time streaming transcription via WebSocket is planned for future releases.

## SDK Examples

### Python Client

```python
import requests
import base64

class HandySTTClient:
    def __init__(self, base_url='http://localhost:9876'):
        self.base_url = base_url

    def health(self):
        """Check if service is healthy"""
        response = requests.get(f'{self.base_url}/health')
        return response.json()['healthy']

    def status(self):
        """Get service status"""
        response = requests.get(f'{self.base_url}/status')
        return response.json()

    def transcribe_file(self, file_path):
        """Transcribe an audio file"""
        with open(file_path, 'rb') as f:
            audio_data = base64.b64encode(f.read()).decode('utf-8')

        response = requests.post(f'{self.base_url}/transcribe', json={
            'command': 'transcribe_audio',
            'audio': audio_data,
            'format': 'wav'
        })

        result = response.json()
        if result['status'] == 'success':
            return result['text']
        else:
            raise Exception(result['error'])

    def record(self, duration_seconds=5):
        """Record and transcribe"""
        import time

        # Start recording
        response = requests.post(f'{self.base_url}/start_recording')
        session_id = response.json()['session_id']

        # Wait
        time.sleep(duration_seconds)

        # Stop and transcribe
        response = requests.post(f'{self.base_url}/stop_recording', json={
            'session_id': session_id
        })

        result = response.json()
        if result['status'] == 'success':
            return result['text']
        else:
            raise Exception(result['error'])

# Usage
client = HandySTTClient()
print(client.status())
text = client.transcribe_file('audio.wav')
print(text)
```

### JavaScript Client

```javascript
class HandySTTClient {
  constructor(baseUrl = 'http://localhost:9876') {
    this.baseUrl = baseUrl;
  }

  async health() {
    const response = await fetch(`${this.baseUrl}/health`);
    const data = await response.json();
    return data.healthy;
  }

  async status() {
    const response = await fetch(`${this.baseUrl}/status`);
    return await response.json();
  }

  async transcribeFile(file) {
    const reader = new FileReader();
    const base64Audio = await new Promise((resolve) => {
      reader.onloadend = () => resolve(reader.result.split(',')[1]);
      reader.readAsDataURL(file);
    });

    const response = await fetch(`${this.baseUrl}/transcribe`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        command: 'transcribe_audio',
        audio: base64Audio,
        format: 'wav'
      })
    });

    const result = await response.json();
    if (result.status === 'success') {
      return result.text;
    } else {
      throw new Error(result.error);
    }
  }

  async startRecording() {
    const response = await fetch(`${this.baseUrl}/start_recording`, {
      method: 'POST'
    });
    const data = await response.json();
    return data.session_id;
  }

  async stopRecording(sessionId) {
    const response = await fetch(`${this.baseUrl}/stop_recording`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ session_id: sessionId })
    });

    const result = await response.json();
    if (result.status === 'success') {
      return result.text;
    } else {
      throw new Error(result.error);
    }
  }
}

// Usage
const client = new HandySTTClient();
const status = await client.status();
console.log(status);
```

## Support

For API questions or issues:
- 📖 Documentation: https://github.com/handystt/handystt
- 🐛 Bug Reports: https://github.com/handystt/handystt/issues
