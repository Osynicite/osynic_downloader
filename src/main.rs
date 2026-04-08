#![cfg(feature = "cli")]

use clap::Parser;
use osynic_downloader::resolver::OsuBeatmapsetResolver;
use osynic_downloader::sources::{ DownloadSource, DownloadSourceType };
use serde::Deserialize;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;
use vielpork::{
    base::{ enums::DownloadResource, structs::DownloadOptions, structs::PathPolicy },
    downloader::Downloader,
    reporters::tui::TuiReporter,
};

#[cfg(feature = "inquire")]
use inquire::{ Select, Text };

#[derive(Parser, Debug)]
#[command(author, version, about = "A fast osu beatmapsets downloader", long_about = None)]
struct CliArgs {
    /// Path to JSON file with beatmapset IDs array
    #[arg(short, long, conflicts_with_all = ["osynic_songs", "single"])]
    beatmapsets: Option<PathBuf>,

    /// Path to JSON file with osynic song details
    #[arg(short = 'n', long, conflicts_with_all = ["beatmapsets", "single"])]
    osynic_songs: Option<PathBuf>,

    /// Single beatmapset ID to download
    #[arg(short = 'i', long, conflicts_with_all = ["beatmapsets", "osynic_songs"])]
    single: Option<String>,

    /// Source to use for downloading. Available sources: OsuDirect | OsuApiV2 | SayoApi | ChimuApi
    #[arg(short, long)]
    source: Option<String>,

    /// Username for source authentication
    #[arg(short, long)]
    username: Option<String>,

    /// Password for source authentication
    #[arg(short, long)]
    password: Option<String>,

    /// Output directory for downloads
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Number of concurrent downloads
    #[arg(short, long)]
    concurrency: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct BeatmapsetList {
    beatmapset_ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct OsynicSong {
    song_id: u64,
}

/// Available download sources
const SOURCES: &[&str] = &["SayoApi", "OsuDirect", "ChimuApi"];

/// Prompt user to select a download source
#[cfg(feature = "inquire")]
fn prompt_source(default: Option<String>) -> Result<String, Box<dyn std::error::Error>> {
    let options = SOURCES.to_vec();
    let selected = if let Some(def) = default {
        if options.contains(&def.as_str()) {
            let default_idx = options
                .iter()
                .position(|&s| s == def)
                .unwrap();
            Select::new("📥 Select download source:", options)
                .with_starting_cursor(default_idx)
                .prompt()?
        } else {
            Select::new("📥 Select download source:", options).prompt()?
        }
    } else {
        Select::new("📥 Select download source:", options).prompt()?
    };
    Ok(selected.to_string())
}

/// Prompt user for output directory
#[cfg(feature = "inquire")]
fn prompt_output(default: Option<PathBuf>) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let default_output = default.unwrap_or_else(|| PathBuf::from("beatmapsets"));
    let output_str = Text::new("📁 Output directory:")
        .with_default(default_output.to_string_lossy().as_ref())
        .prompt()?;
    Ok(PathBuf::from(output_str))
}

/// Prompt user for credentials (username and password)
#[cfg(feature = "inquire")]
fn prompt_credentials() -> Result<(String, String), Box<dyn std::error::Error>> {
    let username = Text::new("👤 Enter username:").prompt()?;
    let password = Text::new("🔑 Enter password:").prompt()?;
    Ok((username, password))
}

/// Prompt user to select operation mode
#[cfg(feature = "inquire")]
fn prompt_operation_mode() -> Result<String, Box<dyn std::error::Error>> {
    let options = vec!["📥 Single beatmapset (-i)", "📦 Batch download (-b)", "📋 Show help"];
    let selected = Select::new("Welcome! What would you like to do?", options).prompt()?;

    // Extract the mode from the selection
    let mode = if selected.contains("single") || selected.contains("Single") {
        "single"
    } else if selected.contains("batch") || selected.contains("Batch") {
        "batch"
    } else {
        "help"
    };

    Ok(mode.to_string())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = CliArgs::parse();

    // Check if any download mode is specified
    let has_mode =
        args.single.is_some() || args.beatmapsets.is_some() || args.osynic_songs.is_some();

    // If no mode is specified, prompt user to choose one
    if !has_mode {
        #[cfg(feature = "inquire")]
        {
            println!("\n🎉 Welcome to osynic-downloader!\n");
            match prompt_operation_mode() {
                Ok(mode) => {
                    if mode == "single" {
                        // Prompt for single beatmapset ID
                        let id = Text::new("🎯 Enter beatmapset ID:").prompt()?;
                        args.single = Some(id);
                    } else if mode == "batch" {
                        // Prompt for JSON file path
                        let path = Text::new("📂 Enter JSON file path (beatmapsets):").prompt()?;
                        args.beatmapsets = Some(PathBuf::from(path));
                    } else {
                        // Show help and exit
                        println!("\n🎉 osynic-downloader v0.1.3");
                        println!("\nA fast osu beatmapsets downloader\n");
                        println!("Usage: osynic-dl [OPTIONS]\n");
                        println!("Download Modes:");
                        println!("  -i, --single <ID>              Download single beatmapset");
                        println!("  -b, --beatmapsets <FILE>       Batch download from JSON file");
                        println!(
                            "  -n, --osynic-songs <FILE>      Download from osynic format JSON\n"
                        );
                        println!("Common Options:");
                        println!(
                            "  -s, --source <SOURCE>          Download source (default: SayoApi)"
                        );
                        println!(
                            "  -o, --output <DIR>             Output directory (default: beatmapsets)"
                        );
                        println!("  -c, --concurrency <NUM>        Concurrent downloads\n");
                        println!("Authentication (if needed):");
                        println!("  -u, --username <USER>          Username");
                        println!("  -p, --password <PASS>          Password\n");
                        println!("Other:");
                        println!("  -h, --help                     Print help");
                        println!("  -V, --version                  Print version\n");
                        println!("Available sources: SayoApi, OsuDirect, ChimuApi\n");
                        return Ok(());
                    }
                }
                Err(_) => {
                    return Err("User cancelled operation".into());
                }
            }
        }
        #[cfg(not(feature = "inquire"))]
        {
            eprintln!("Error: Please specify -i, -b, or -n option");
            eprintln!("Use 'osynic-dl --help' for more information");
            return Err("No download mode specified".into());
        }
    }

    // Determine if we're in interactive mode (only for source and output)
    let is_single_mode = args.single.is_some();
    let needs_param_input = args.source.is_none() || args.output.is_none();

    // Get source
    let source = if let Some(src) = args.source {
        if !SOURCES.contains(&src.as_str()) {
            return Err(format!("Invalid source: {}. Available: {:?}", src, SOURCES).into());
        }
        src
    } else if
        needs_param_input &&
        (is_single_mode || args.beatmapsets.is_some() || args.osynic_songs.is_some())
    {
        #[cfg(feature = "inquire")]
        {
            prompt_source(None)?
        }
        #[cfg(not(feature = "inquire"))]
        {
            "SayoApi".to_string()
        }
    } else {
        "SayoApi".to_string()
    };

    if source == "OsuApiV2" {
        return Err("OsuApiV2 is not supported now.".into());
    }

    // Get output directory
    let output = if let Some(out) = args.output {
        out
    } else if
        needs_param_input &&
        (is_single_mode || args.beatmapsets.is_some() || args.osynic_songs.is_some())
    {
        #[cfg(feature = "inquire")]
        {
            prompt_output(None)?
        }
        #[cfg(not(feature = "inquire"))]
        {
            PathBuf::from("beatmapsets")
        }
    } else {
        PathBuf::from("beatmapsets")
    };

    // Get concurrency (single mode defaults to 1)
    let concurrency = if is_single_mode {
        args.concurrency.unwrap_or(1)
    } else {
        args.concurrency.unwrap_or(4)
    };

    let download_source = DownloadSource::from(DownloadSourceType::from(source.as_str()));

    // Check if credentials are required and prompt if necessary
    if
        download_source.requires_osu_credentials &&
        (args.username.is_none() || args.password.is_none())
    {
        #[cfg(feature = "inquire")]
        {
            match prompt_credentials() {
                Ok((username, password)) => {
                    args.username = Some(username);
                    args.password = Some(password);
                }
                Err(_) => {
                    return Err("User cancelled credential input".into());
                }
            }
        }
        #[cfg(not(feature = "inquire"))]
        {
            return Err("Username and password are required for this source".into());
        }
    }

    // Build resource list
    let resources: Vec<DownloadResource> = if let Some(beatmapsets_path) = &args.beatmapsets {
        // Handle beatmapsets batch mode
        let json_data = tokio::fs::read_to_string(beatmapsets_path).await?;
        let list: BeatmapsetList = serde_json::from_str(&json_data)?;
        list.beatmapset_ids
            .into_iter()
            .map(|id| {
                DownloadResource::Params(
                    vec![
                        id,
                        source.clone(),
                        args.username.clone().unwrap_or_default(),
                        args.password.clone().unwrap_or_default()
                    ]
                )
            })
            .collect()
    } else if let Some(songs_path) = &args.osynic_songs {
        // Handle osynic songs mode
        let json_data = tokio::fs::read_to_string(songs_path).await?;
        let songs: Vec<OsynicSong> = serde_json::from_str(&json_data)?;
        songs
            .into_iter()
            .map(|song| {
                DownloadResource::Params(
                    vec![
                        song.song_id.to_string(),
                        source.clone(),
                        args.username.clone().unwrap_or_default(),
                        args.password.clone().unwrap_or_default()
                    ]
                )
            })
            .collect()
    } else if let Some(single_id) = &args.single {
        // Handle single beatmapset mode
        vec![
            DownloadResource::Params(
                vec![
                    single_id.clone(),
                    source.clone(),
                    args.username.clone().unwrap_or_default(),
                    args.password.clone().unwrap_or_default()
                ]
            )
        ]
    } else {
        return Err("Either beatmapsets, osynic_songs, or single must be provided".into());
    };

    println!(
        "\n🚀 Starting download | Source: {} | Output: {} | Concurrency: {}\n",
        source,
        output.display(),
        concurrency
    );

    let path_policy = PathPolicy::new().with_naming("custom").with_template("{{filename}}");

    let options = DownloadOptions::default()
        .with_save_path(output.to_string_lossy().into_owned())
        .with_concurrency(concurrency as u32)
        .with_path_policy(path_policy);

    let downloader = Arc::new(
        Mutex::new(
            Downloader::new(
                options,
                Box::new(OsuBeatmapsetResolver::new()),
                Box::new(TuiReporter::new())
            )
        )
    );

    downloader.lock().await.start(resources).await?;

    // Keep the program running until all downloads complete
    loop {
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    }
}
