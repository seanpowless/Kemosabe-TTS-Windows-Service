use anyhow::{Context, Result};
use std::sync::Arc;
use parking_lot::Mutex;
use std::time::{Duration, Instant};
use tracing::{info, warn, debug};

/// Voice Activity Detection (VAD) processor
/// Uses Silero VAD for detecting speech in audio
pub struct VadProcessor {
    threshold: f32,
    silence_duration: Duration,
    sample_rate: u32,
}

impl VadProcessor {
    pub fn new(threshold: f32, silence_duration_ms: u64, sample_rate: u32) -> Self {
        Self {
            threshold,
            silence_duration: Duration::from_millis(silence_duration_ms),
            sample_rate,
        }
    }

    /// Detect if audio contains speech
    /// Returns true if speech is detected above threshold
    pub fn detect_speech(&self, audio: &[f32]) -> bool {
        // In production, integrate with Silero VAD:
        // let vad = silero_vad::Vad::new()?;
        // let probability = vad.process(audio)?;
        // probability > self.threshold

        // Mock implementation: simple energy-based detection
        let energy = self.calculate_energy(audio);
        energy > self.threshold
    }

    /// Process audio stream and detect speech segments
    /// Returns audio chunks when speech is detected followed by silence
    pub fn process_stream(
        &self,
        audio: &[f32],
    ) -> Option<Vec<f32>> {
        // In production, implement proper VAD segmentation
        // For now, return the audio if speech is detected
        if self.detect_speech(audio) {
            Some(audio.to_vec())
        } else {
            None
        }
    }

    fn calculate_energy(&self, audio: &[f32]) -> f32 {
        if audio.is_empty() {
            return 0.0;
        }
        let sum: f32 = audio.iter().map(|x| x * x).sum();
        (sum / audio.len() as f32).sqrt()
    }
}

/// Audio capture session
/// Manages recording from microphone and buffering audio
pub struct AudioSession {
    session_id: String,
    buffer: Arc<Mutex<Vec<f32>>>,
    is_recording: Arc<Mutex<bool>>,
    start_time: Instant,
}

impl AudioSession {
    pub fn new(session_id: String) -> Self {
        Self {
            session_id,
            buffer: Arc::new(Mutex::new(Vec::new())),
            is_recording: Arc::new(Mutex::new(false)),
            start_time: Instant::now(),
        }
    }

    /// Start recording from default microphone
    pub async fn start_recording(&self) -> Result<()> {
        info!("Starting audio recording for session {}", self.session_id);

        *self.is_recording.lock() = true;

        // In production, initialize audio capture with cpal:
        //
        // let host = cpal::default_host();
        // let device = host.default_input_device()
        //     .context("No input device available")?;
        //
        // let config = device.default_input_config()?;
        //
        // let buffer = self.buffer.clone();
        // let stream = device.build_input_stream(
        //     &config.into(),
        //     move |data: &[f32], _: &cpal::InputCallbackInfo| {
        //         buffer.lock().extend_from_slice(data);
        //     },
        //     |err| eprintln!("Audio error: {}", err),
        //     None,
        // )?;
        //
        // stream.play()?;

        Ok(())
    }

    /// Stop recording and return captured audio
    pub async fn stop_recording(&self) -> Result<Vec<f32>> {
        info!("Stopping audio recording for session {}", self.session_id);

        *self.is_recording.lock() = false;

        let audio = self.buffer.lock().clone();

        info!(
            "Captured {} samples ({:.2}s) for session {}",
            audio.len(),
            audio.len() as f32 / 16000.0,
            self.session_id
        );

        Ok(audio)
    }

    pub fn is_recording(&self) -> bool {
        *self.is_recording.lock()
    }

    pub fn session_id(&self) -> &str {
        &self.session_id
    }
}

/// Convert WAV bytes to PCM f32 samples
pub fn decode_wav(wav_data: &[u8]) -> Result<Vec<f32>> {
    let cursor = std::io::Cursor::new(wav_data);
    let reader = hound::WavReader::new(cursor)
        .context("Failed to parse WAV file")?;

    let spec = reader.spec();
    info!(
        "WAV format: {} channels, {} Hz, {} bits",
        spec.channels, spec.sample_rate, spec.bits_per_sample
    );

    // Convert to f32 samples
    let samples: Result<Vec<f32>> = match spec.sample_format {
        hound::SampleFormat::Float => reader
            .into_samples::<f32>()
            .map(|s| s.context("Failed to read sample"))
            .collect(),
        hound::SampleFormat::Int => {
            let max_value = 2_i32.pow(spec.bits_per_sample as u32 - 1) as f32;
            reader
                .into_samples::<i32>()
                .map(|s| s.map(|v| v as f32 / max_value).context("Failed to read sample"))
                .collect()
        }
    };

    let mut samples = samples?;

    // Convert to mono if stereo
    if spec.channels == 2 {
        samples = samples
            .chunks(2)
            .map(|chunk| (chunk[0] + chunk[1]) / 2.0)
            .collect();
    }

    // Resample to 16kHz if needed
    if spec.sample_rate != 16000 {
        samples = resample(&samples, spec.sample_rate, 16000);
    }

    Ok(samples)
}

/// Simple linear resampling
/// In production, use a proper resampling library like libsamplerate
fn resample(input: &[f32], input_rate: u32, output_rate: u32) -> Vec<f32> {
    if input_rate == output_rate {
        return input.to_vec();
    }

    let ratio = input_rate as f32 / output_rate as f32;
    let output_len = (input.len() as f32 / ratio) as usize;

    (0..output_len)
        .map(|i| {
            let src_pos = i as f32 * ratio;
            let src_index = src_pos as usize;

            if src_index >= input.len() - 1 {
                input[input.len() - 1]
            } else {
                // Linear interpolation
                let frac = src_pos - src_index as f32;
                input[src_index] * (1.0 - frac) + input[src_index + 1] * frac
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vad_processor() {
        let vad = VadProcessor::new(0.5, 1500, 16000);

        // Silent audio
        let silent: Vec<f32> = vec![0.0; 16000];
        assert!(!vad.detect_speech(&silent));

        // Loud audio
        let loud: Vec<f32> = vec![0.8; 16000];
        assert!(vad.detect_speech(&loud));
    }

    #[test]
    fn test_resample() {
        let input: Vec<f32> = (0..48000).map(|i| (i as f32 / 48000.0)).collect();
        let output = resample(&input, 48000, 16000);

        assert_eq!(output.len(), 16000);
    }
}
