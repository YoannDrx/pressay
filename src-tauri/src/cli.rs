use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug, Clone, Default)]
#[command(name = "pressay", about = "Pressay - local-first dictation")]
pub struct CliArgs {
    /// On Windows the OS launches the executable with a URL as a positional
    /// argument. The deep-link plugin consumes it from argv. Keep its contents
    /// out of the managed CLI state because OAuth URLs can contain credentials.
    #[arg(hide = true, value_name = "PRESSAY_URL", value_parser = accept_protocol_launch)]
    pub protocol_launch: Option<()>,

    /// Start with the main window hidden
    #[arg(long)]
    pub start_hidden: bool,

    /// Disable the system tray icon
    #[arg(long)]
    pub no_tray: bool,

    /// Toggle transcription on/off (sent to running instance)
    #[arg(long)]
    pub toggle_transcription: bool,

    /// Toggle transcription with post-processing on/off (sent to running instance)
    #[arg(long)]
    pub toggle_post_process: bool,

    /// Cancel the current operation (sent to running instance)
    #[arg(long)]
    pub cancel: bool,

    /// Enable debug mode with verbose logging
    #[arg(long)]
    pub debug: bool,

    /// Transcribe this WAV (16 kHz mono) headlessly and exit. Runs the same
    /// batch transcription path as the app — no mic, no VAD, no download
    /// (the model must already be installed).
    #[arg(short = 'f', long, value_name = "WAV")]
    pub transcribe_file: Option<PathBuf>,

    /// Model id to load for --transcribe-file (default: the selected model).
    #[arg(long)]
    pub model: Option<String>,

    /// Recognition language for --transcribe-file (e.g. en, fr, auto).
    /// Overrides this invocation only; does not change saved preferences.
    #[arg(long, requires = "transcribe_file")]
    pub language: Option<String>,

    /// Hard-select the compute device for --transcribe-file by its registry
    /// index (see --list-devices). Omit to use the persisted accelerator
    /// setting. transcribe-cpp (whisper-family) models only.
    #[arg(long, value_name = "N")]
    pub device_index: Option<usize>,

    /// List the transcribe-cpp compute devices (with indices) and exit.
    #[arg(long)]
    pub list_devices: bool,

    /// List the available models (with ids) and exit. Pass an id to --model.
    /// Honors --json for machine-readable output.
    #[arg(long)]
    pub list_models: bool,

    /// Repeat the transcription N times (best_ms reports the fastest run).
    #[arg(long, value_name = "N")]
    pub repeat: Option<usize>,

    /// Emit --transcribe-file results as JSON.
    #[arg(long)]
    pub json: bool,
}

fn accept_protocol_launch(value: &str) -> Result<(), String> {
    match url::Url::parse(value) {
        Ok(url) if url.scheme() == "pressay" => Ok(()),
        _ => Err("expected a Pressay URL".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_launch_reaches_the_deep_link_plugin() {
        assert!(CliArgs::try_parse_from(["pressay", "pressay://guide/translate"]).is_ok());
        assert!(CliArgs::try_parse_from(["pressay", "https://example.test/"]).is_err());
    }

    #[test]
    fn file_language_override_requires_a_file() {
        assert!(CliArgs::try_parse_from(["pressay", "--language", "en"]).is_err());
        let args = CliArgs::try_parse_from([
            "pressay",
            "--transcribe-file",
            "synthetic.wav",
            "--language",
            "en",
        ])
        .unwrap();
        assert_eq!(args.language.as_deref(), Some("en"));
    }
}
