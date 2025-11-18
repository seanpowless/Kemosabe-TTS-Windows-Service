const SERVICE_URL = 'http://localhost:9876';
let recording = false;
let sessionId = null;
let lastTranscription = '';

// DOM elements
const recordBtn = document.getElementById('record');
const pasteBtn = document.getElementById('paste');
const statusDiv = document.getElementById('status');
const resultDiv = document.getElementById('result');

// Event listeners
recordBtn.addEventListener('click', toggleRecording);
pasteBtn.addEventListener('click', pasteLast);

// Initialize
checkStatus();

async function toggleRecording() {
  if (!recording) {
    await startRecording();
  } else {
    await stopRecording();
  }
}

async function startRecording() {
  try {
    recordBtn.disabled = true;
    statusDiv.textContent = 'Starting recording...';

    const response = await fetch(`${SERVICE_URL}/start_recording`, {
      method: 'POST'
    });

    if (!response.ok) {
      const error = await response.json();
      throw new Error(error.error || 'Failed to start recording');
    }

    const data = await response.json();

    if (data.status === 'recording') {
      recording = true;
      sessionId = data.session_id;
      recordBtn.textContent = 'Stop Recording';
      recordBtn.classList.add('recording');
      recordBtn.disabled = false;
      statusDiv.textContent = 'Recording...';
      statusDiv.className = 'status online';
    }
  } catch (error) {
    console.error('Start recording error:', error);
    statusDiv.textContent = `Error: ${error.message}`;
    statusDiv.className = 'status offline';
    recordBtn.disabled = false;
  }
}

async function stopRecording() {
  try {
    recordBtn.disabled = true;
    statusDiv.textContent = 'Processing...';

    const response = await fetch(`${SERVICE_URL}/stop_recording`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ session_id: sessionId })
    });

    if (!response.ok) {
      const error = await response.json();
      throw new Error(error.error || 'Failed to stop recording');
    }

    const data = await response.json();

    recording = false;
    sessionId = null;
    recordBtn.textContent = 'Start Recording';
    recordBtn.classList.remove('recording');
    recordBtn.disabled = false;

    if (data.status === 'success') {
      lastTranscription = data.text;
      displayResult(data.text, data.processing_time_ms);
      statusDiv.textContent = 'Ready';
      statusDiv.className = 'status online';
    }
  } catch (error) {
    console.error('Stop recording error:', error);
    statusDiv.textContent = `Error: ${error.message}`;
    statusDiv.className = 'status offline';
    recordBtn.disabled = false;
    recording = false;
    sessionId = null;
    recordBtn.textContent = 'Start Recording';
    recordBtn.classList.remove('recording');
  }
}

async function pasteLast() {
  if (!lastTranscription) {
    statusDiv.textContent = 'No transcription to paste';
    setTimeout(() => checkStatus(), 2000);
    return;
  }

  try {
    const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });

    await chrome.scripting.executeScript({
      target: { tabId: tab.id },
      func: (text) => {
        const el = document.activeElement;
        if (el && (el.tagName === 'TEXTAREA' || el.tagName === 'INPUT' || el.isContentEditable)) {
          if (el.isContentEditable) {
            // For contenteditable elements
            document.execCommand('insertText', false, text);
          } else {
            // For input/textarea
            const start = el.selectionStart;
            const end = el.selectionEnd;
            const value = el.value;
            el.value = value.substring(0, start) + text + value.substring(end);
            el.selectionStart = el.selectionEnd = start + text.length;

            // Trigger input event for frameworks like React
            el.dispatchEvent(new Event('input', { bubbles: true }));
          }
        } else {
          // Fallback to clipboard
          navigator.clipboard.writeText(text);
        }
      },
      args: [lastTranscription]
    });

    statusDiv.textContent = 'Pasted!';
    setTimeout(() => checkStatus(), 1000);
  } catch (error) {
    console.error('Paste error:', error);
    // Fallback to clipboard
    try {
      await navigator.clipboard.writeText(lastTranscription);
      statusDiv.textContent = 'Copied to clipboard';
      setTimeout(() => checkStatus(), 2000);
    } catch (clipError) {
      statusDiv.textContent = 'Paste failed';
      setTimeout(() => checkStatus(), 2000);
    }
  }
}

async function checkStatus() {
  try {
    const response = await fetch(`${SERVICE_URL}/status`, {
      signal: AbortSignal.timeout(2000)
    });

    if (!response.ok) {
      throw new Error('Service not responding');
    }

    const data = await response.json();

    if (data.status === 'ready') {
      statusDiv.textContent = 'Service Ready';
      statusDiv.className = 'status online';
      recordBtn.disabled = false;
    } else {
      statusDiv.textContent = `Service: ${data.status}`;
      statusDiv.className = 'status';
      recordBtn.disabled = data.status !== 'ready';
    }
  } catch (error) {
    console.error('Status check error:', error);
    statusDiv.textContent = 'Service Offline';
    statusDiv.className = 'status offline';
    recordBtn.disabled = true;
  }
}

function displayResult(text, processingTime) {
  resultDiv.innerHTML = `
    ${text}
    <div class="processing-time">${processingTime}ms</div>
  `;
  resultDiv.classList.add('visible');
}

// Refresh status every 5 seconds
setInterval(checkStatus, 5000);
