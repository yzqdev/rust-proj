use std::io::{self, Read, Write};
use std::path::PathBuf;

use anyhow::{anyhow, Context, Result};
use clap::{Parser, Subcommand};
use textkit::{byte_frequencies, count, md5_file, reverse, slug};

#[derive(Debug, Parser)]
#[command(
    name = "textkit",
    version,
    about = "Small text processing CLI.",
    after_help = "Examples:\n  textkit reverse \"Hello\"\n  Get-Content input.txt -Raw | textkit count\n  textkit slug \"  Hello, Rust!  \""
)]
struct Args {
    #[command(subcommand)]
    command: Command,

    /// Read input from this file instead of stdin
    #[arg(short, long, global = true, value_name = "FILE")]
    input: Option<PathBuf>,

    /// Write output to this file instead of stdout
    #[arg(short, long, global = true, value_name = "FILE")]
    output: Option<PathBuf>,

    /// Overwrite an existing output file
    #[arg(long, global = true)]
    force: bool,

    /// Show size, elapsed time and throughput on stderr
    #[arg(long, global = true)]
    stats: bool,

    /// Machine-readable output where available
    #[arg(long, global = true)]
    json: bool,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Reverse text by Unicode grapheme clusters
    Reverse {
        /// Text to process; reads stdin when omitted
        text: Option<String>,
    },
    /// Count characters, words, and lines
    Count {
        /// Text to process; reads stdin when omitted
        text: Option<String>,
    },
    /// Convert text into a lowercase ASCII slug
    Slug {
        /// Text to process; reads stdin when omitted
        text: Option<String>,
    },
    /// Count byte frequencies
    Bytes {
        /// Text to process; reads stdin when omitted
        text: Option<String>,
    },
    /// Compute MD5 of a file (streamed or mmap for large files)
    Md5File {
        /// File to hash
        file: PathBuf,
    },
}

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let args = Args::parse();
    let command = args.command;
    if matches!(command, Command::Md5File { .. }) {
        return run_md5_file(
            command,
            args.output.as_deref(),
            args.force,
            args.stats,
            args.json,
        );
    }

    let inline_text = match &command {
        Command::Reverse { text }
        | Command::Count { text }
        | Command::Slug { text }
        | Command::Bytes { text } => text.clone(),
        Command::Md5File { .. } => unreachable!(),
    };
    let input = match inline_text {
        Some(text) => text,
        None => read_input(args.input.as_deref())?,
    };

    let output = match command {
        Command::Reverse { .. } => format!("{}\n", reverse(&input)),
        Command::Count { .. } => {
            let stats = count(&input);
            if args.json {
                format!(
                    "{{\"chars\":{},\"words\":{},\"lines\":{}}}\n",
                    stats.chars, stats.words, stats.lines
                )
            } else {
                format!(
                    "chars: {}\nwords: {}\nlines: {}\n",
                    stats.chars, stats.words, stats.lines
                )
            }
        }
        Command::Slug { .. } => format!("{}\n", slug(&input)),
        Command::Bytes { .. } => {
            let mut lines = Vec::new();
            for (byte, count) in byte_frequencies(&input) {
                if args.json {
                    lines.push(format!("{{\"byte\":{byte},\"count\":{count}}}"));
                } else {
                    lines.push(format!("{byte:02X}: {count}"));
                }
            }
            format!("{}\n", lines.join("\n"))
        }
        Command::Md5File { .. } => unreachable!(),
    };

    write_output(args.output.as_deref(), &output, args.force)
}

fn run_md5_file(
    command: Command,
    output_path: Option<&std::path::Path>,
    force: bool,
    stats: bool,
    json: bool,
) -> Result<()> {
    let Command::Md5File { file } = command else {
        unreachable!()
    };
    let result = md5_file(&file)?;
    let output = if json {
        format!(
            "{{\"md5\":\"{}\",\"bytes\":{},\"mmap\":{}}}\n",
            result.digest, result.bytes, result.mmap
        )
    } else {
        format!("{}\n", result.digest)
    };
    write_output(output_path, &output, force)?;

    let seconds = result.elapsed.as_secs_f64();
    let mode = if result.mmap { "mmap" } else { "stream" };
    let throughput = if seconds > 0.0 {
        result.bytes as f64 / seconds / 1024.0 / 1024.0
    } else {
        0.0
    };
    if stats {
        eprintln!(
            "file: {}\nbytes: {}\nmode: {}\nelapsed: {:.3}s\nthroughput: {:.1} MiB/s",
            file.display(),
            result.bytes,
            mode,
            seconds,
            throughput
        );
    } else {
        eprintln!(
            "elapsed: {:.3}s ({}, {:.1} MiB/s)",
            seconds, mode, throughput
        );
    }
    Ok(())
}

fn read_input(path: Option<&std::path::Path>) -> Result<String> {
    let mut bytes = Vec::new();
    match path {
        Some(path) => {
            let mut file = std::fs::File::open(path)
                .with_context(|| format!("failed to open {}", path.display()))?;
            file.read_to_end(&mut bytes)
                .with_context(|| format!("failed to read {}", path.display()))?;
        }
        None => {
            io::stdin()
                .read_to_end(&mut bytes)
                .context("failed to read stdin")?;
        }
    }
    String::from_utf8(bytes).context("input is not valid UTF-8")
}

fn write_output(path: Option<&std::path::Path>, text: &str, force: bool) -> Result<()> {
    match path {
        Some(path) => {
            if path.exists() && !force {
                return Err(anyhow!(
                    "output file already exists: {} (use --force to overwrite)",
                    path.display()
                ));
            }
            let mut file = std::fs::File::create(path)
                .with_context(|| format!("failed to create {}", path.display()))?;
            file.write_all(text.as_bytes())
                .with_context(|| format!("failed to write {}", path.display()))?;
        }
        None => {
            io::stdout()
                .write_all(text.as_bytes())
                .context("failed to write stdout")?;
        }
    }
    Ok(())
}
