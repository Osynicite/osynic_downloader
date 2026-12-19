#![cfg(feature = "cli")]

use clap::{CommandFactory, Parser};
use osynic_downloader::cli::{
    BeatmapsetList, CliArgs, OsynicSong, SOURCES, default_concurrency, prompt_credentials,
    prompt_operation_mode, prompt_output, prompt_source,
};
use osynic_downloader::resolver::{OsuBeatmapsetResolver, parse_beatmapset_id};
use osynic_downloader::sources::{DownloadSource, DownloadSourceType};
use std::time::{Duration, Instant};
use vielpork::base::enums::{DownloadResource, TaskState};
use vielpork::base::structs::{DownloadOptions, PathPolicy};
use vielpork::downloader::Downloader;
use vielpork::reporters::tui::TuiReporter;

const STARTUP_GRACE: Duration = Duration::from_secs(10);
const POLL_INTERVAL: Duration = Duration::from_millis(200);

#[derive(Debug, Default, PartialEq, Eq)]
struct DownloadSummary {
    total: usize,
    succeeded: usize,
    failed: usize,
}

impl DownloadSummary {
    fn all_succeeded(&self) -> bool {
        self.failed == 0
    }
}

/// 等待 `Downloader::start` 在后台创建的任务全部进入终态。
///
/// 若在宽限期内没有任何任务被创建（例如所有资源都在解析阶段失败），返回错误而不是无限挂起。
async fn wait_for_downloads(
    downloader: &Downloader,
    startup_grace: Duration,
    poll_interval: Duration,
) -> Result<DownloadSummary, Box<dyn std::error::Error>> {
    let started = Instant::now();
    loop {
        let tasks = downloader.get_tasks().await;
        if tasks.is_empty() {
            if started.elapsed() >= startup_grace {
                return Err("No download tasks were started".into());
            }
        } else {
            let mut summary = DownloadSummary {
                total: tasks.len(),
                ..DownloadSummary::default()
            };
            let mut all_terminal = true;
            for task in &tasks {
                let state = *task.state.read().await;
                match state {
                    TaskState::Completed => summary.succeeded += 1,
                    TaskState::Failed | TaskState::Canceled => summary.failed += 1,
                    TaskState::Pending | TaskState::Downloading | TaskState::Paused => {
                        all_terminal = false;
                    }
                }
            }
            if all_terminal {
                return Ok(summary);
            }
        }
        tokio::time::sleep(poll_interval).await;
    }
}

fn resource_for(
    id: &str,
    source: &str,
    username: Option<&str>,
    password: Option<&str>,
) -> Result<DownloadResource, String> {
    parse_beatmapset_id(id).map_err(str::to_string)?;
    Ok(DownloadResource::Params(vec![
        id.to_string(),
        source.to_string(),
        username.unwrap_or_default().to_string(),
        password.unwrap_or_default().to_string(),
    ]))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = CliArgs::parse();

    let has_mode =
        args.single.is_some() || args.beatmapsets.is_some() || args.osynic_songs.is_some();

    if !has_mode {
        match prompt_operation_mode()? {
            mode if mode == "single" => {
                let id = inquire::Text::new("Enter beatmapset ID:").prompt()?;
                args.single = Some(id);
            }
            mode if mode == "batch" => {
                let path = inquire::Text::new("Enter JSON file path (beatmapsets):").prompt()?;
                args.beatmapsets = Some(std::path::PathBuf::from(path));
            }
            _ => {
                let mut command = CliArgs::command();
                command.print_help()?;
                println!("\nAvailable sources: {}", SOURCES.join(", "));
                return Ok(());
            }
        }
    }

    let is_single_mode = args.single.is_some();
    let needs_param_input = args.source.is_none() || args.output.is_none();

    let source = if let Some(src) = args.source.take() {
        src
    } else if needs_param_input {
        prompt_source(None)?
    } else {
        "SayoApi".to_string()
    };

    let output = if let Some(out) = args.output.take() {
        out
    } else if needs_param_input {
        prompt_output(None)?
    } else {
        std::path::PathBuf::from("beatmapsets")
    };

    let concurrency = args
        .concurrency
        .unwrap_or_else(|| default_concurrency(is_single_mode));

    let download_source = DownloadSource::from(DownloadSourceType::from(source.as_str()));

    if download_source.requires_osu_credentials
        && (args.username.is_none() || args.password.is_none())
    {
        let (username, password) = prompt_credentials()?;
        args.username = Some(username);
        args.password = Some(password);
    }

    let resources: Vec<DownloadResource> = if let Some(beatmapsets_path) = &args.beatmapsets {
        let json_data = tokio::fs::read_to_string(beatmapsets_path).await?;
        let list: BeatmapsetList = serde_json::from_str(&json_data)?;
        list.beatmapset_ids
            .iter()
            .map(|id| {
                resource_for(
                    id,
                    &source,
                    args.username.as_deref(),
                    args.password.as_deref(),
                )
            })
            .collect::<Result<Vec<_>, String>>()?
    } else if let Some(songs_path) = &args.osynic_songs {
        let json_data = tokio::fs::read_to_string(songs_path).await?;
        let songs: Vec<OsynicSong> = serde_json::from_str(&json_data)?;
        songs
            .iter()
            .map(|song| {
                resource_for(
                    &song.song_id.to_string(),
                    &source,
                    args.username.as_deref(),
                    args.password.as_deref(),
                )
            })
            .collect::<Result<Vec<_>, String>>()?
    } else if let Some(single_id) = &args.single {
        vec![resource_for(
            single_id,
            &source,
            args.username.as_deref(),
            args.password.as_deref(),
        )?]
    } else {
        return Err("Either beatmapsets, osynic_songs, or single must be provided".into());
    };

    if resources.is_empty() {
        return Err("No beatmapset IDs to download".into());
    }

    println!(
        "\nStarting download | Source: {} | Output: {} | Concurrency: {}\n",
        source,
        output.display(),
        concurrency
    );

    let path_policy = PathPolicy::new()
        .with_naming("custom")
        .with_template("{{filename}}");

    let options = DownloadOptions::default()
        .with_save_path(output.to_string_lossy().into_owned())
        .with_concurrency(concurrency as u32)
        .with_path_policy(path_policy);

    let downloader = Downloader::new(
        options,
        Box::new(OsuBeatmapsetResolver::new()),
        Box::new(TuiReporter::new()),
    );

    downloader.start(resources).await?;

    let summary = wait_for_downloads(&downloader, STARTUP_GRACE, POLL_INTERVAL).await?;
    if summary.all_succeeded() {
        println!("Downloaded {} beatmapset(s)", summary.succeeded);
        Ok(())
    } else {
        Err(format!("{} of {} download(s) failed", summary.failed, summary.total).into())
    }
}
