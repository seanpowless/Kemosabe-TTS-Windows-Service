use crate::audio::{AudioSession, VadProcessor, decode_wav};
use crate::config::Config;
use crate::transcription::{TranscriptionEngine, TranscriptionResult};
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::{get, post},
    Router,
};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use tower_http::cors::CorsLayer;
use tracing::{info, error, warn};

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    pub transcription_engine: Arc<TranscriptionEngine>,
    pub vad_processor: Arc<VadProcessor>,
    pub sessions: Arc<Mutex<HashMap<String, Arc<AudioSession>>>>,
    pub start_time: Instant,
    pub version: String,
}

/// Request for transcription endpoint
#[derive(Debug, Deserialize)]
pub struct TranscribeRequest {
    pub command: String,
    #[serde(default)]
    pub audio: Option<String>,
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default = "default_sample_rate")]
    pub sample_rate: u32,
}

fn default_format() -> String {
    "wav".to_string()
}

fn default_sample_rate() -> u32 {
    16000
}

/// Success response for transcription
#[derive(Debug, Serialize)]
pub struct TranscribeResponse {
    pub status: String,
    pub text: String,
    pub processing_time_ms: u64,
    pub model: String,
}

/// Error response
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub status: String,
    pub error: String,
    pub code: String,
}

/// Status response
#[derive(Debug, Serialize)]
pub struct StatusResponse {
    pub status: String,
    pub model_loaded: bool,
    pub model_name: String,
    pub audio_device: String,
    pub version: String,
    pub uptime_seconds: u64,
}

/// Recording session response
#[derive(Debug, Serialize)]
pub struct RecordingResponse {
    pub status: String,
    pub session_id: String,
}

/// Stop recording request
#[derive(Debug, Deserialize)]
pub struct StopRecordingRequest {
    pub session_id: String,
}

/// Health check response
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub healthy: bool,
}

/// Create HTTP server router
pub fn create_router(state: AppState) -> Router {
    let mut router = Router::new()
        .route("/transcribe", post(transcribe_handler))
        .route("/status", get(status_handler))
        .route("/start_recording", post(start_recording_handler))
        .route("/stop_recording", post(stop_recording_handler))
        .route("/health", get(health_handler))
        .with_state(state);

    // Add CORS if enabled in config
    // Note: In production, read this from config
    // router = router.layer(CorsLayer::permissive());

    router
}

/// POST /transcribe - Transcribe audio data
async fn transcribe_handler(
    State(state): State<AppState>,
    Json(request): Json<TranscribeRequest>,
) -> Result<Json<TranscribeResponse>, (StatusCode, Json<ErrorResponse>)> {
    info!("Transcribe request: command={}", request.command);

    match request.command.as_str() {
        "transcribe_audio" => {
            let audio_base64 = request.audio.ok_or_else(|| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(ErrorResponse {
                        status: "error".to_string(),
                        error: "Missing audio data".to_string(),
                        code: "MISSING_AUDIO".to_string(),
                    }),
                )
            })?;

            // Decode base64 audio
            let audio_bytes = base64::decode(&audio_base64).map_err(|e| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(ErrorResponse {
                        status: "error".to_string(),
                        error: format!("Invalid base64 audio: {}", e),
                        code: "INVALID_BASE64".to_string(),
                    }),
                )
            })?;

            // Decode WAV to PCM samples
            let audio_samples = decode_wav(&audio_bytes).map_err(|e| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(ErrorResponse {
                        status: "error".to_string(),
                        error: format!("Failed to decode audio: {}", e),
                        code: "DECODE_ERROR".to_string(),
                    }),
                )
            })?;

            // Transcribe
            let result = state
                .transcription_engine
                .transcribe(&audio_samples)
                .await
                .map_err(|e| {
                    error!("Transcription failed: {}", e);
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(ErrorResponse {
                            status: "error".to_string(),
                            error: format!("Transcription failed: {}", e),
                            code: "TRANSCRIPTION_ERROR".to_string(),
                        }),
                    )
                })?;

            Ok(Json(TranscribeResponse {
                status: "success".to_string(),
                text: result.text,
                processing_time_ms: result.processing_time_ms,
                model: state.transcription_engine.model_name().to_string(),
            }))
        }
        _ => Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                status: "error".to_string(),
                error: format!("Unknown command: {}", request.command),
                code: "UNKNOWN_COMMAND".to_string(),
            }),
        )),
    }
}

/// GET /status - Get service status
async fn status_handler(
    State(state): State<AppState>,
) -> Json<StatusResponse> {
    let uptime = state.start_time.elapsed().as_secs();

    Json(StatusResponse {
        status: if state.transcription_engine.is_loaded() {
            "ready".to_string()
        } else {
            "loading".to_string()
        },
        model_loaded: state.transcription_engine.is_loaded(),
        model_name: state.transcription_engine.model_name().to_string(),
        audio_device: "Default Microphone".to_string(), // In production, get actual device
        version: state.version.clone(),
        uptime_seconds: uptime,
    })
}

/// POST /start_recording - Start recording audio
async fn start_recording_handler(
    State(state): State<AppState>,
) -> Result<Json<RecordingResponse>, (StatusCode, Json<ErrorResponse>)> {
    let session_id = uuid::Uuid::new_v4().to_string();
    let session = Arc::new(AudioSession::new(session_id.clone()));

    session.start_recording().await.map_err(|e| {
        error!("Failed to start recording: {}", e);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                status: "error".to_string(),
                error: format!("Failed to start recording: {}", e),
                code: "RECORDING_START_ERROR".to_string(),
            }),
        )
    })?;

    state.sessions.lock().insert(session_id.clone(), session);

    info!("Started recording session: {}", session_id);

    Ok(Json(RecordingResponse {
        status: "recording".to_string(),
        session_id,
    }))
}

/// POST /stop_recording - Stop recording and transcribe
async fn stop_recording_handler(
    State(state): State<AppState>,
    Json(request): Json<StopRecordingRequest>,
) -> Result<Json<TranscribeResponse>, (StatusCode, Json<ErrorResponse>)> {
    info!("Stop recording request: session_id={}", request.session_id);

    // Get session
    let session = {
        let sessions = state.sessions.lock();
        sessions.get(&request.session_id).cloned()
    };

    let session = session.ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                status: "error".to_string(),
                error: "Session not found".to_string(),
                code: "SESSION_NOT_FOUND".to_string(),
            }),
        )
    })?;

    // Stop recording
    let audio = session.stop_recording().await.map_err(|e| {
        error!("Failed to stop recording: {}", e);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                status: "error".to_string(),
                error: format!("Failed to stop recording: {}", e),
                code: "RECORDING_STOP_ERROR".to_string(),
            }),
        )
    })?;

    // Remove session
    state.sessions.lock().remove(&request.session_id);

    // Transcribe
    let result = state
        .transcription_engine
        .transcribe(&audio)
        .await
        .map_err(|e| {
            error!("Transcription failed: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    status: "error".to_string(),
                    error: format!("Transcription failed: {}", e),
                    code: "TRANSCRIPTION_ERROR".to_string(),
                }),
            )
        })?;

    Ok(Json(TranscribeResponse {
        status: "success".to_string(),
        text: result.text,
        processing_time_ms: result.processing_time_ms,
        model: state.transcription_engine.model_name().to_string(),
    }))
}

/// GET /health - Health check
async fn health_handler() -> Json<HealthResponse> {
    Json(HealthResponse { healthy: true })
}

/// Run the HTTP server
pub async fn run_server(config: Config, state: AppState) -> anyhow::Result<()> {
    let addr = format!("{}:{}", config.server.host, config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;

    info!("HTTP server listening on {}", addr);

    let app = create_router(state);

    axum::serve(listener, app).await?;

    Ok(())
}
