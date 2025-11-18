mod audio;
mod config;
mod logging;
mod server;
mod transcription;

#[cfg(windows)]
mod service;

use anyhow::Result;
use std::env;

#[cfg(windows)]
use tracing::error;

fn main() -> Result<()> {
    // Check if running as Windows service or standalone
    let args: Vec<String> = env::args().collect();

    if args.len() > 1 {
        match args[1].as_str() {
            "standalone" => {
                // Run in standalone mode (for testing)
                run_standalone()
            }
            "--help" | "-h" => {
                print_help();
                Ok(())
            }
            _ => {
                eprintln!("Unknown argument: {}", args[1]);
                print_help();
                std::process::exit(1);
            }
        }
    } else {
        // Run as Windows service
        #[cfg(windows)]
        {
            if let Err(e) = service::run() {
                error!("Service error: {:?}", e);
                return Err(anyhow::anyhow!("Service error: {:?}", e));
            }
            Ok(())
        }

        #[cfg(not(windows))]
        {
            eprintln!("This service is designed to run on Windows only.");
            eprintln!("Use 'standalone' mode for testing on other platforms:");
            eprintln!("  handystt-service standalone");
            std::process::exit(1);
        }
    }
}

fn run_standalone() -> Result<()> {
    use crate::config::Config;
    use crate::logging;
    use crate::server::{run_server, AppState};
    use crate::audio::VadProcessor;
    use crate::transcription::TranscriptionEngine;
    use std::collections::HashMap;
    use std::sync::Arc;
    use std::time::Instant;
    use parking_lot::Mutex;

    println!("HandySTT Service - Standalone Mode");
    println!("===================================\n");

    // Load configuration
    let config = Config::load()?;
    println!("Configuration loaded from: C:\\ProgramData\\HandySTT\\config.json");

    // Initialize logging
    logging::init_logging(&config.logging)?;
    println!("Logging initialized");

    // Create Tokio runtime
    let runtime = tokio::runtime::Runtime::new()?;

    runtime.block_on(async {
        // Create transcription engine
        let engine = Arc::new(TranscriptionEngine::new(
            config.model.name.clone(),
            config.model.path.clone(),
        ));

        // Load model if configured
        if config.model.load_on_startup {
            println!("Loading Parakeet V2 model...");
            if let Err(e) = engine.load_model().await {
                eprintln!("WARNING: Failed to load model: {}", e);
                eprintln!("Service will continue but transcription will fail.");
                eprintln!("To use transcription, ensure the model is downloaded to:");
                eprintln!("  {:?}", config.model.path);
            } else {
                println!("Model loaded successfully!");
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

        println!("\nHTTP Server starting on {}:{}", config.server.host, config.server.port);
        println!("Press Ctrl+C to stop\n");

        // Run server
        run_server(config, state).await
    })?;

    Ok(())
}

fn print_help() {
    println!("HandySTT Service - Speech-to-Text Windows Service");
    println!();
    println!("USAGE:");
    println!("  handystt-service              Run as Windows service (default)");
    println!("  handystt-service standalone   Run in standalone mode (for testing)");
    println!("  handystt-service --help       Show this help message");
    println!();
    println!("INSTALLATION:");
    println!("  Use the installer to install the service, or manually:");
    println!("  sc create HandySTT binPath=\"C:\\Program Files\\HandySTT\\handystt-service.exe\"");
    println!("  sc config HandySTT start=auto");
    println!("  sc start HandySTT");
    println!();
    println!("For more information, see README.md");
}
