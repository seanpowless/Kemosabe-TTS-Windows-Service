#![cfg(windows)]

use crate::config::Config;
use crate::logging;
use crate::server::{run_server, AppState};
use crate::audio::VadProcessor;
use crate::transcription::TranscriptionEngine;
use std::collections::HashMap;
use std::ffi::OsString;
use std::sync::Arc;
use std::time::{Duration, Instant};
use parking_lot::Mutex;
use tracing::{error, info};
use windows_service::{
    define_windows_service,
    service::{
        ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus,
        ServiceType,
    },
    service_control_handler::{self, ServiceControlHandlerResult},
    service_dispatcher,
};

const SERVICE_NAME: &str = "HandySTT";
const SERVICE_TYPE: ServiceType = ServiceType::OWN_PROCESS;

/// Windows service entry point
pub fn run() -> windows_service::Result<()> {
    service_dispatcher::start(SERVICE_NAME, ffi_service_main)
}

define_windows_service!(ffi_service_main, service_main);

/// Service main function
fn service_main(_arguments: Vec<OsString>) {
    if let Err(e) = run_service() {
        error!("Service error: {}", e);
    }
}

/// Run the actual service
fn run_service() -> anyhow::Result<()> {
    // Load configuration
    let config = Config::load()?;

    // Initialize logging
    logging::init_logging(&config.logging)?;

    info!("HandySTT Service starting...");

    // Create event handler
    let (shutdown_tx, mut shutdown_rx) = tokio::sync::mpsc::channel::<()>(1);

    let event_handler = move |control_event| -> ServiceControlHandlerResult {
        match control_event {
            ServiceControl::Stop | ServiceControl::Shutdown => {
                info!("Service stop requested");
                let _ = shutdown_tx.try_send(());
                ServiceControlHandlerResult::NoError
            }
            ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
            _ => ServiceControlHandlerResult::NotImplemented,
        }
    };

    // Register service control handler
    let status_handle = service_control_handler::register(SERVICE_NAME, event_handler)?;

    // Set service as running
    status_handle.set_service_status(ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state: ServiceState::Running,
        controls_accepted: ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN,
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
        process_id: None,
    })?;

    info!("Service status set to RUNNING");

    // Create Tokio runtime
    let runtime = tokio::runtime::Runtime::new()?;

    // Run the service
    runtime.block_on(async {
        // Create transcription engine
        let engine = Arc::new(TranscriptionEngine::new(
            config.model.name.clone(),
            config.model.path.clone(),
        ));

        // Load model if configured
        if config.model.load_on_startup {
            info!("Loading model on startup...");
            if let Err(e) = engine.load_model().await {
                error!("Failed to load model: {}. Service will continue but transcription will fail.", e);
                // Continue anyway - model might be loaded on first request
            }
        }

        // Create VAD processor
        let vad = Arc::new(VadProcessor::new(
            config.audio.vad_threshold,
            config.audio.silence_duration_ms,
            config.audio.sample_rate,
        ));

        // Create application state
        let state = AppState {
            transcription_engine: engine,
            vad_processor: vad,
            sessions: Arc::new(Mutex::new(HashMap::new())),
            start_time: Instant::now(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        };

        // Run server
        let server_config = config.clone();
        let server_handle = tokio::spawn(async move {
            if let Err(e) = run_server(server_config, state).await {
                error!("Server error: {}", e);
            }
        });

        // Wait for shutdown signal
        shutdown_rx.recv().await;

        info!("Shutdown signal received, stopping service...");

        // Abort server
        server_handle.abort();
    });

    // Set service as stopped
    status_handle.set_service_status(ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state: ServiceState::Stopped,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
        process_id: None,
    })?;

    info!("Service stopped");

    Ok(())
}
