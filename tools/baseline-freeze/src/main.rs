use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::Parser;
use mineradio_core::baseline::{required_baseline_ids, BaselineCapture, BaselineManifest};

#[derive(Debug, Parser)]
#[command(name = "baseline-freeze")]
#[command(about = "Validate Mineradio visual baseline capture files")]
struct Args {
    #[arg(long)]
    source_root: PathBuf,

    #[arg(long)]
    baseline_dir: PathBuf,

    #[arg(long, default_value = "required-captures.json")]
    required_file: String,

    #[arg(long, default_value = "manifest.json")]
    output_file: String,
}

fn validate_captures(captures: &[BaselineCapture]) -> Result<()> {
    let required_ids = required_baseline_ids();
    let known_ids = required_ids.iter().copied().collect::<BTreeSet<_>>();
    let mut declared_ids = BTreeSet::new();

    for capture in captures {
        let id = capture.id.as_str();
        if !declared_ids.insert(id) {
            anyhow::bail!("required-captures.json contains duplicate id {id}");
        }
        if !known_ids.contains(id) {
            anyhow::bail!("required-captures.json contains unknown id {id}");
        }
        if capture.file_name.trim().is_empty() {
            anyhow::bail!("required-captures.json contains empty file_name for id {id}");
        }
    }

    for expected in required_ids {
        if !declared_ids.contains(expected) {
            anyhow::bail!("required-captures.json is missing required id {expected}");
        }
    }

    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();
    let required_path = args.baseline_dir.join(&args.required_file);
    let required_text = fs::read_to_string(&required_path)
        .with_context(|| format!("failed to read {}", required_path.display()))?;
    let captures: Vec<BaselineCapture> = serde_json::from_str(&required_text)
        .with_context(|| format!("failed to parse {}", required_path.display()))?;
    validate_captures(&captures)?;

    let missing_capture_ids = captures
        .iter()
        .filter(|capture| {
            !Path::new(&args.baseline_dir)
                .join(&capture.file_name)
                .exists()
        })
        .map(|capture| capture.id.clone())
        .collect::<Vec<_>>();

    let manifest = BaselineManifest {
        generated_by: "baseline-freeze".to_string(),
        source_project_root: args.source_root.display().to_string(),
        captures,
        missing_capture_ids,
    };

    let output_path = args.baseline_dir.join(&args.output_file);
    let output_text = serde_json::to_string_pretty(&manifest)?;
    fs::write(&output_path, output_text)
        .with_context(|| format!("failed to write {}", output_path.display()))?;

    if manifest.missing_capture_ids.is_empty() {
        println!("Baseline manifest written: {}", output_path.display());
    } else {
        println!(
            "Baseline manifest written with {} missing captures: {}",
            manifest.missing_capture_ids.len(),
            output_path.display()
        );
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use mineradio_core::baseline::BaselineKind;

    use super::*;

    fn capture(id: &str, file_name: &str) -> BaselineCapture {
        BaselineCapture {
            id: id.to_string(),
            kind: BaselineKind::Screenshot,
            file_name: file_name.to_string(),
            width: 1280,
            height: 720,
            description: format!("capture {id}"),
        }
    }

    #[test]
    fn rejects_duplicate_capture_ids() {
        let captures = vec![
            capture("normal-playback-1280x720", "normal-playback-1280x720.png"),
            capture("normal-playback-1280x720", "normal-playback-duplicate.png"),
        ];

        let error = validate_captures(&captures).expect_err("duplicate ids should fail");
        assert!(error.to_string().contains("duplicate"));
        assert!(error.to_string().contains("normal-playback-1280x720"));
    }

    #[test]
    fn rejects_unknown_capture_ids() {
        let captures = vec![capture("unknown-capture", "unknown-capture.png")];

        let error = validate_captures(&captures).expect_err("unknown ids should fail");
        assert!(error.to_string().contains("unknown"));
        assert!(error.to_string().contains("unknown-capture"));
    }

    #[test]
    fn rejects_empty_file_names() {
        let captures = vec![capture("normal-playback-1280x720", "   ")];

        let error = validate_captures(&captures).expect_err("empty file_name should fail");
        assert!(error.to_string().contains("file_name"));
        assert!(error.to_string().contains("normal-playback-1280x720"));
    }
}
