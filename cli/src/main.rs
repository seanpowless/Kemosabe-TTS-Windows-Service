use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use colored::*;
use serde::{Deserialize, Serialize};
use std::io::{self, Write};

const SERVICE_URL: &str = "http://localhost:9876";

#[derive(Parser)]
#[command(name = "handystt")]
#[command(about = "HandySTT CLI - Control the HandySTT speech-to-text service", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Service URL (default: http://localhost:9876)
    #[arg(long, global = true, default_value = SERVICE_URL)]
    url: String,
}

#[derive(Subcommand)]
enum Commands {
    /// Start recording audio from microphone
    Record,

    /// Transcribe an audio file
    Transcribe {
        /// Path to audio file (WAV format)
        file: String,
    },

    /// Get service status
    Status,

    /// Test service connectivity
    Test,
}

#[derive(Debug, Serialize)]
struct TranscribeRequest {
    command: String,
    audio: Option<String>,
    format: String,
}

#[derive(Debug, Deserialize)]
struct TranscribeResponse {
    status: String,
    text: String,
    processing_time_ms: u64,
    model: String,
}

#[derive(Debug, Deserialize)]
struct StatusResponse {
    status: String,
    model_loaded: bool,
    model_name: String,
    audio_device: String,
    version: String,
    uptime_seconds: u64,
}

#[derive(Debug, Deserialize)]
struct RecordingResponse {
    status: String,
    session_id: String,
}

#[derive(Debug, Deserialize)]
struct StopRecordingRequest {
    session_id: String,
}

#[derive(Debug, Deserialize)]
struct HealthResponse {
    healthy: bool,
}

#[derive(Debug, Deserialize)]
struct ErrorResponse {
    status: String,
    error: String,
    code: String,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Record => record(&cli.url).await,
        Commands::Transcribe { file } => transcribe(&cli.url, &file).await,
        Commands::Status => status(&cli.url).await,
        Commands::Test => test(&cli.url).await,
    };

    if let Err(e) = result {
        eprintln!("{} {}", "Error:".red().bold(), e);
        std::process::exit(1);
    }
}

async fn record(url: &str) -> Result<()> {
    let client = reqwest::Client::new();

    println!("{}", "Starting recording...".yellow());

    // Start recording
    let response = client
        .post(format!("{}/start_recording", url))
        .send()
        .await
        .context("Failed to connect to service. Is it running?")?;

    if !response.status().is_success() {
        let error: ErrorResponse = response.json().await?;
        anyhow::bail!("{}: {}", error.code, error.error);
    }

    let recording: RecordingResponse = response.json().await?;
    let session_id = recording.session_id;

    println!("{}", "Recording... Press Enter to stop.".green());

    // Wait for user input
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    println!("{}", "Stopping recording...".yellow());

    // Stop recording
    let response = client
        .post(format!("{}/stop_recording", url))
        .json(&serde_json::json!({ "session_id": session_id }))
        .send()
        .await?;

    if !response.status().is_success() {
        let error: ErrorResponse = response.json().await?;
        anyhow::bail!("{}: {}", error.code, error.error);
    }

    let result: TranscribeResponse = response.json().await?;

    println!();
    println!("{}", "Transcription:".cyan().bold());
    println!("{}", result.text);
    println!();
    println!(
        "{} {} ms, model: {}",
        "Processed in".dimmed(),
        result.processing_time_ms.to_string().green(),
        result.model.dimmed()
    );

    Ok(())
}

async fn transcribe(url: &str, file_path: &str) -> Result<()> {
    let client = reqwest::Client::new();

    println!("{} {}", "Reading audio file:".yellow(), file_path);

    // Read audio file
    let audio_data = std::fs::read(file_path)
        .context("Failed to read audio file")?;

    // Encode to base64
    let base64_audio = base64::encode(&audio_data);

    println!("{}", "Sending to service...".yellow());

    // Send transcription request
    let request = TranscribeRequest {
        command: "transcribe_audio".to_string(),
        audio: Some(base64_audio),
        format: "wav".to_string(),
    };

    let response = client
        .post(format!("{}/transcribe", url))
        .json(&request)
        .send()
        .await
        .context("Failed to connect to service. Is it running?")?;

    if !response.status().is_success() {
        let error: ErrorResponse = response.json().await?;
        anyhow::bail!("{}: {}", error.code, error.error);
    }

    let result: TranscribeResponse = response.json().await?;

    println!();
    println!("{}", "Transcription:".cyan().bold());
    println!("{}", result.text);
    println!();
    println!(
        "{} {} ms, model: {}",
        "Processed in".dimmed(),
        result.processing_time_ms.to_string().green(),
        result.model.dimmed()
    );

    Ok(())
}

async fn status(url: &str) -> Result<()> {
    let client = reqwest::Client::new();

    let response = client
        .get(format!("{}/status", url))
        .send()
        .await
        .context("Failed to connect to service. Is it running?")?;

    if !response.status().is_success() {
        anyhow::bail!("Service returned error: {}", response.status());
    }

    let status: StatusResponse = response.json().await?;

    println!();
    println!("{}", "HandySTT Service Status".cyan().bold());
    println!("{}", "======================".cyan());
    println!();
    println!("  {:<20} {}", "Status:", format_status(&status.status));
    println!("  {:<20} {}", "Version:", status.version.white());
    println!("  {:<20} {}", "Model Loaded:", format_bool(status.model_loaded));
    println!("  {:<20} {}", "Model Name:", status.model_name.white());
    println!("  {:<20} {}", "Audio Device:", status.audio_device.white());
    println!("  {:<20} {}", "Uptime:", format_uptime(status.uptime_seconds));
    println!();

    Ok(())
}

async fn test(url: &str) -> Result<()> {
    let client = reqwest::Client::new();

    print!("{} {} ... ", "Testing connection to".yellow(), url);
    io::stdout().flush()?;

    let response = client
        .get(format!("{}/health", url))
        .send()
        .await;

    match response {
        Ok(resp) => {
            if resp.status().is_success() {
                let health: HealthResponse = resp.json().await?;
                if health.healthy {
                    println!("{}", "OK".green().bold());
                    println!("{}", "Service is running and healthy.".green());
                } else {
                    println!("{}", "DEGRADED".yellow().bold());
                    println!("{}", "Service is running but not healthy.".yellow());
                }
            } else {
                println!("{}", "ERROR".red().bold());
                anyhow::bail!("Service returned status: {}", resp.status());
            }
        }
        Err(e) => {
            println!("{}", "FAILED".red().bold());
            anyhow::bail!("Connection failed: {}", e);
        }
    }

    Ok(())
}

fn format_status(status: &str) -> String {
    match status {
        "ready" => status.green().bold().to_string(),
        "loading" => status.yellow().bold().to_string(),
        _ => status.red().bold().to_string(),
    }
}

fn format_bool(value: bool) -> String {
    if value {
        "Yes".green().to_string()
    } else {
        "No".red().to_string()
    }
}

fn format_uptime(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;

    if hours > 0 {
        format!("{}h {}m {}s", hours, minutes, secs).white().to_string()
    } else if minutes > 0 {
        format!("{}m {}s", minutes, secs).white().to_string()
    } else {
        format!("{}s", secs).white().to_string()
    }
}
