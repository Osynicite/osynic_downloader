use clap::Parser;
use serde::Deserialize;
use std::path::PathBuf;

/// CLI 可用的下载源。`OsuApiV2` 在库层有配置，但尚未接入 CLI。
pub const SOURCES: &[&str] = &["SayoApi", "OsuDirect", "ChimuApi"];

pub const MIN_CONCURRENCY: usize = 1;
pub const MAX_CONCURRENCY: usize = 16;
pub const DEFAULT_SINGLE_CONCURRENCY: usize = 1;
pub const DEFAULT_BATCH_CONCURRENCY: usize = 4;

#[derive(Parser, Debug)]
#[command(author, version, about = "An osu! beatmapset downloader", long_about = None)]
pub struct CliArgs {
    /// Path to JSON file with beatmapset IDs array
    #[arg(short, long, conflicts_with_all = ["osynic_songs", "single"])]
    pub beatmapsets: Option<PathBuf>,

    /// Path to JSON file with osynic song details
    #[arg(short = 'n', long, conflicts_with_all = ["beatmapsets", "single"])]
    pub osynic_songs: Option<PathBuf>,

    /// Single beatmapset ID to download
    #[arg(short = 'i', long, conflicts_with_all = ["beatmapsets", "osynic_songs"], value_parser = parse_single_id)]
    pub single: Option<String>,

    /// Source to use for downloading: SayoApi | OsuDirect | ChimuApi
    #[arg(short, long, value_parser = parse_source)]
    pub source: Option<String>,

    /// Username for source authentication
    #[arg(short, long)]
    pub username: Option<String>,

    /// Password for source authentication (may be visible in process arguments)
    #[arg(short, long)]
    pub password: Option<String>,

    /// Output directory for downloads
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// Number of concurrent downloads (1-16)
    #[arg(short, long, value_parser = parse_concurrency)]
    pub concurrency: Option<usize>,
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct BeatmapsetList {
    pub beatmapset_ids: Vec<String>,
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct OsynicSong {
    pub song_id: u64,
}

/// 解析并校验 `--concurrency`，允许范围为 1..=16。
pub fn parse_concurrency(value: &str) -> Result<usize, String> {
    let parsed: usize = value
        .parse()
        .map_err(|_| format!("invalid concurrency `{value}`: expected an integer in 1..=16"))?;
    if (MIN_CONCURRENCY..=MAX_CONCURRENCY).contains(&parsed) {
        Ok(parsed)
    } else {
        Err(format!(
            "invalid concurrency `{value}`: expected an integer in {MIN_CONCURRENCY}..={MAX_CONCURRENCY}"
        ))
    }
}

/// 解析并校验 `--source`。
pub fn parse_source(value: &str) -> Result<String, String> {
    if SOURCES.contains(&value) {
        Ok(value.to_string())
    } else {
        Err(format!(
            "invalid source `{value}`: possible values are {}",
            SOURCES.join(", ")
        ))
    }
}

/// 解析并校验 `--single` 的 beatmapset ID；保留原字符串，由解析器再次校验。
pub fn parse_single_id(value: &str) -> Result<String, String> {
    crate::resolver::parse_beatmapset_id(value)
        .map(|_| value.to_string())
        .map_err(|error| format!("{error}: `{value}`"))
}

/// 按模式返回默认并发数：单条 1，批量 4。
pub fn default_concurrency(is_single: bool) -> usize {
    if is_single {
        DEFAULT_SINGLE_CONCURRENCY
    } else {
        DEFAULT_BATCH_CONCURRENCY
    }
}

#[cfg(feature = "inquire")]
use inquire::{Password, Select, Text};

/// Prompt user to select a download source
#[cfg(feature = "inquire")]
pub fn prompt_source(default: Option<String>) -> Result<String, Box<dyn std::error::Error>> {
    let options = SOURCES.to_vec();
    let mut select = Select::new("Select download source:", options);
    if let Some(def) = default {
        if let Some(index) = SOURCES.iter().position(|&source| source == def.as_str()) {
            select = select.with_starting_cursor(index);
        }
    }
    Ok(select.prompt()?.to_string())
}

/// Prompt user for output directory
#[cfg(feature = "inquire")]
pub fn prompt_output(default: Option<PathBuf>) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let default_output = default.unwrap_or_else(|| PathBuf::from("beatmapsets"));
    let output_str = Text::new("Output directory:")
        .with_default(default_output.to_string_lossy().as_ref())
        .prompt()?;
    Ok(PathBuf::from(output_str))
}

/// Prompt user for credentials (username and password); the password is not echoed.
#[cfg(feature = "inquire")]
pub fn prompt_credentials() -> Result<(String, String), Box<dyn std::error::Error>> {
    let username = Text::new("Enter username:").prompt()?;
    let password = Password::new("Enter password:")
        .without_confirmation()
        .prompt()?;
    Ok((username, password))
}

/// Prompt user to select operation mode
#[cfg(feature = "inquire")]
pub fn prompt_operation_mode() -> Result<String, Box<dyn std::error::Error>> {
    let options = vec!["Single beatmapset (-i)", "Batch download (-b)", "Show help"];
    let selected = Select::new("Welcome! What would you like to do?", options).prompt()?;

    let mode = if selected.contains("Single") {
        "single"
    } else if selected.contains("Batch") {
        "batch"
    } else {
        "help"
    };

    Ok(mode.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::error::ErrorKind;

    fn parse(args: &[&str]) -> CliArgs {
        CliArgs::try_parse_from(args).expect("arguments should parse")
    }

    fn parse_error(args: &[&str]) -> clap::Error {
        CliArgs::try_parse_from(args).expect_err("arguments should be rejected")
    }

    #[test]
    fn parses_single_mode_with_explicit_options() {
        let args = parse(&[
            "osynic-dl",
            "-i",
            "1538879",
            "-s",
            "SayoApi",
            "-o",
            "out",
            "-c",
            "8",
        ]);
        assert_eq!(args.single.as_deref(), Some("1538879"));
        assert_eq!(args.source.as_deref(), Some("SayoApi"));
        assert_eq!(args.output, Some(PathBuf::from("out")));
        assert_eq!(args.concurrency, Some(8));
        assert!(args.beatmapsets.is_none());
    }

    #[test]
    fn accepts_concurrency_bounds_and_rejects_out_of_range() {
        assert_eq!(parse(&["osynic-dl", "-c", "1"]).concurrency, Some(1));
        assert_eq!(parse(&["osynic-dl", "-c", "16"]).concurrency, Some(16));
        for value in ["0", "17", "abc", "-1", "999999999999999999999999"] {
            let error = parse_error(&["osynic-dl", &format!("--concurrency={value}")]);
            assert_eq!(error.kind(), ErrorKind::ValueValidation, "{value}");
            assert!(error.to_string().contains("concurrency"), "{value}");
        }
    }

    #[test]
    fn default_concurrency_depends_on_mode() {
        assert_eq!(default_concurrency(true), 1);
        assert_eq!(default_concurrency(false), 4);
        assert_eq!(default_concurrency(false), DEFAULT_BATCH_CONCURRENCY);
    }

    #[test]
    fn only_wired_sources_are_accepted_by_cli() {
        for source in SOURCES {
            assert_eq!(
                parse(&["osynic-dl", "-s", source]).source.as_deref(),
                Some(*source)
            );
        }
        for source in ["OsuApiV2", "sayoapi", "SAYOAPI", "unknown", ""] {
            let error = parse_error(&["osynic-dl", "-s", source]);
            assert_eq!(error.kind(), ErrorKind::ValueValidation, "{source}");
            assert!(error.to_string().contains("invalid source"), "{source}");
        }
    }

    #[test]
    fn single_id_must_be_non_zero_ascii_digits() {
        assert_eq!(
            parse(&["osynic-dl", "-i", "00123"]).single.as_deref(),
            Some("00123")
        );
        for value in ["0", "abc", "+1", "-1", "4294967296", "1 2"] {
            let error = parse_error(&["osynic-dl", &format!("--single={value}")]);
            assert_eq!(error.kind(), ErrorKind::ValueValidation, "{value}");
        }
    }

    #[test]
    fn input_modes_conflict_with_each_other() {
        let error = parse_error(&["osynic-dl", "-i", "123", "-b", "sets.json"]);
        assert_eq!(error.kind(), ErrorKind::ArgumentConflict);
        let error = parse_error(&["osynic-dl", "-n", "songs.json", "-b", "sets.json"]);
        assert_eq!(error.kind(), ErrorKind::ArgumentConflict);
    }

    #[test]
    fn beatmapsets_fixture_is_parseable_and_uses_valid_ids() {
        let list: BeatmapsetList =
            serde_json::from_str(include_str!("../json/sets.json")).expect("valid sets fixture");
        assert!(list.beatmapset_ids.len() >= 2);
        for id in &list.beatmapset_ids {
            assert!(crate::resolver::parse_beatmapset_id(id).is_ok(), "{id}");
        }
    }

    #[test]
    fn songs_fixture_is_parseable_and_uses_valid_ids() {
        let songs: Vec<OsynicSong> =
            serde_json::from_str(include_str!("../json/songs.json")).expect("valid songs fixture");
        assert!(songs.len() >= 2);
        for song in &songs {
            assert!(crate::resolver::parse_beatmapset_id(&song.song_id.to_string()).is_ok());
        }
    }

    #[test]
    fn bare_invocation_parses_without_a_mode() {
        let args = parse(&["osynic-dl"]);
        assert!(args.single.is_none());
        assert!(args.beatmapsets.is_none());
        assert!(args.osynic_songs.is_none());
    }
}
