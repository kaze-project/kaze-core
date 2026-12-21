//! `kaze-serve`: OpenAI-compatible HTTP over a manifest.
//!
//! `--manifest`, `--kernels` and `--weights` name the artifact, the same
//! three flags `kaze run` takes; the first weights entry's checkpoint
//! directory is also what the frontend reads (config, tokenizer, chat
//! template, stop tokens). A server names every input on its command line; `kaze.toml`
//! is the kernel-development loop's file and this binary never reads it.

#![deny(unsafe_code)]

use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;

#[derive(Parser)]
#[command(name = "kaze-serve", version, about = "serve a kaze manifest over an OpenAI-compatible HTTP endpoint")]
struct Cli {
    /// Manifest JSON (must pass verification)
    #[arg(long)]
    manifest: PathBuf,
    /// Directory of cubins, resolved by their pinned sha256; a manifest of
    /// registry refs needs none
    #[arg(long)]
    kernels: Option<PathBuf>,
    /// Checkpoint directories or .safetensors files, one flag each (a
    /// manifest with a topology may write `{ep}` / `{tp}` and `*` for the
    /// rank's shard)
    #[arg(long, required = true)]
    weights: Vec<String>,
    #[command(flatten)]
    opts: kaze_serve::ServeOpts,
}

fn main() -> Result<()> {
    kaze_serve::logline::init();
    let cli = Cli::parse();
    let art = kaze_serve::Artifacts { manifest: cli.manifest, kernels: cli.kernels, weights: cli.weights };
    kaze_serve::serve(cli.opts, art)
}
