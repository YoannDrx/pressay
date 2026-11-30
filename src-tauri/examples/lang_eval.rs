//! Runs French recordings through Parakeet V3 (and optionally Whisper) the way
//! Pressay does, and reports which ones come out in English and whether the
//! language guard catches them.
//!
//! cargo run --release --example lang_eval -- <models_dir> <wav>...
//!
//! `PRESSAY_EVAL_WHISPER=<gguf>` re-runs flagged outputs with that Whisper
//! model, as the rescue does; `PRESSAY_EVAL_ALWAYS=1` re-runs every output (to
//! time the rescue); `PRESSAY_EVAL_RUNS=<n>` repeats each file.

use std::path::PathBuf;
use std::time::Instant;

use pressay_app_lib::audio_toolkit::{read_wav_samples, reads_as_english_instead_of};
use transcribe_cpp::{Model, ModelOptions, RunOptions, Task};

fn pad_short_clip(samples: Vec<f32>) -> Vec<f32> {
    const RATE: usize = 16_000;
    if samples.is_empty() || samples.len() >= RATE {
        return samples;
    }
    let mut padded = vec![0.0; RATE / 4];
    padded.extend_from_slice(&samples);
    if padded.len() < RATE * 3 / 2 {
        padded.resize(RATE * 3 / 2, 0.0);
    }
    padded
}

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let models = PathBuf::from(args.next().expect("models dir"));
    let wavs: Vec<String> = args.collect();
    transcribe_cpp::init_logging();
    transcribe_cpp::init_backends_default().ok();

    let parakeet = Model::load_with(
        models.join("parakeet-tdt-0.6b-v3-Q8_0.gguf"),
        &ModelOptions::default(),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))?;
    let mut session = parakeet.session().map_err(|e| anyhow::anyhow!("{e}"))?;
    let whisper_name = std::env::var("PRESSAY_EVAL_WHISPER").ok();
    let mut whisper = match &whisper_name {
        Some(name) => Some(
            Model::load_with(models.join(name), &ModelOptions::default())
                .map_err(|e| anyhow::anyhow!("{e}"))?
                .session()
                .map_err(|e| anyhow::anyhow!("{e}"))?,
        ),
        None => None,
    };
    let runs: usize = std::env::var("PRESSAY_EVAL_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);

    let options = RunOptions {
        task: Task::Transcribe,
        language: Some("fr".into()),
        ..Default::default()
    };
    let (mut english, mut caught) = (0, 0);
    for wav in &wavs {
        let audio = pad_short_clip(read_wav_samples(wav)?);
        for run in 0..runs {
            let text = session
                .run(&audio, &options)
                .map_err(|e| anyhow::anyhow!("{e}"))?
                .text;
            let guard = reads_as_english_instead_of(&text, "fr");
            let mut line = format!(
                "{}{}\tguard={}\t{}",
                wav.rsplit('/').next().unwrap_or(wav),
                if runs > 1 {
                    format!("#{run}")
                } else {
                    String::new()
                },
                guard,
                text.trim()
            );
            if guard || std::env::var("PRESSAY_EVAL_ALWAYS").is_ok() {
                caught += 1;
                if let Some(w) = whisper.as_mut() {
                    let started = Instant::now();
                    let rescued = w
                        .run(&audio, &options)
                        .map_err(|e| anyhow::anyhow!("{e}"))?
                        .text;
                    line.push_str(&format!(
                        "\n\t-> whisper ({} ms): {}",
                        started.elapsed().as_millis(),
                        rescued.trim()
                    ));
                }
            }
            if text.is_ascii() && !text.trim().is_empty() {
                english += 1;
            }
            println!("{line}");
        }
    }
    eprintln!("guard fired on {caught} outputs; {english} outputs have no accented letter");
    Ok(())
}
