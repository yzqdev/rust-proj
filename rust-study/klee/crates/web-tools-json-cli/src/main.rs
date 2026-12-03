use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};
use clap::{Parser, ValueEnum};
use web_tools_json_core::{json_to_toml_with_mode, ConvertMode};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum ModeArg {
    Strict,
    Compatible,
}

#[derive(Debug, Parser)]
#[command(
    name = "json2toml",
    version,
    about = "Convert JSON to TOML from a file or standard input.",
    after_help = "Examples:\n  json2toml input.json\n  json2toml input.json -o output.toml\n  Get-Content input.json -Raw | json2toml"
)]
struct Args {
    /// Input JSON file; read from stdin when omitted or set to '-'
    input: Option<PathBuf>,

    /// Write TOML to this file
    #[arg(short, long, value_name = "FILE")]
    output: Option<PathBuf>,

    /// Write TOML to stdout (default when no output file is given)
    #[arg(long)]
    stdout: bool,

    /// Conversion strategy
    #[arg(long, value_enum, default_value = "strict")]
    mode: ModeArg,

    /// Reject incompatible data (same as --mode strict)
    #[arg(long, conflicts_with = "mode")]
    strict: bool,

    /// Skip JSON null entries instead of failing
    #[arg(long, conflicts_with = "mode")]
    compatible: bool,

    /// Reduce non-essential output
    #[arg(short, long)]
    quiet: bool,

    /// Overwrite an existing output file
    #[arg(long)]
    force: bool,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let args = Args::parse();
    let mode = resolve_mode(&args)?;

    if args.output.is_some() && args.stdout {
        return Err(anyhow!("--output and --stdout cannot be used together"));
    }

    let input = read_input(args.input.as_deref())?;
    let output = json_to_toml_with_mode(&input, mode)
        .map_err(|error| anyhow!("conversion failed: {error}"))?;

    match args.output.as_deref() {
        Some(path) => {
            if path.exists() && !args.force {
                return Err(anyhow!(
                    "output file already exists: {} (use --force to overwrite)",
                    path.display()
                ));
            }
            if let Some(parent) = path.parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent).with_context(|| {
                        format!("failed to create directory {}", parent.display())
                    })?;
                }
            }
            let mut file = std::fs::File::create(path)
                .with_context(|| format!("failed to create {}", path.display()))?;
            file.write_all(output.as_bytes())
                .with_context(|| format!("failed to write {}", path.display()))?;
            if !args.quiet {
                eprintln!("wrote {}", path.display());
            }
        }
        None => {
            io::stdout()
                .write_all(output.as_bytes())
                .context("failed to write to stdout")?;
        }
    }

    Ok(())
}

fn resolve_mode(args: &Args) -> Result<ConvertMode> {
    if args.strict {
        return Ok(ConvertMode::Strict);
    }
    if args.compatible {
        return Ok(ConvertMode::Compatible);
    }
    match args.mode {
        ModeArg::Strict => Ok(ConvertMode::Strict),
        ModeArg::Compatible => Ok(ConvertMode::Compatible),
    }
}

fn read_input(path: Option<&Path>) -> Result<String> {
    let mut bytes = Vec::new();
    match path {
        None => {
            io::stdin()
                .read_to_end(&mut bytes)
                .context("failed to read stdin")?;
        }
        Some(path) if path == Path::new("-") => {
            io::stdin()
                .read_to_end(&mut bytes)
                .context("failed to read stdin")?;
        }
        Some(path) => {
            let mut file = std::fs::File::open(path)
                .with_context(|| format!("failed to open {}", path.display()))?;
            file.read_to_end(&mut bytes)
                .with_context(|| format!("failed to read {}", path.display()))?;
        }
    }
    String::from_utf8(bytes).context("input is not valid UTF-8")
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_definition_is_valid() {
        Args::command().debug_assert();
    }

    #[test]
    fn strict_alias_is_rejected_with_mode() {
        assert!(Args::try_parse_from(["json2toml", "--mode", "compatible", "--strict"]).is_err());
    }

    #[test]
    fn compatible_alias_selects_compatible_mode() {
        let args = Args::try_parse_from(["json2toml", "--compatible"]).unwrap();
        assert!(matches!(
            resolve_mode(&args).unwrap(),
            ConvertMode::Compatible
        ));
    }

    #[test]
    fn path_with_spaces_is_parsed() {
        let args = Args::try_parse_from(["json2toml", "C:/tmp/my input.json", "--stdout"]).unwrap();
        assert_eq!(args.input, Some(PathBuf::from("C:/tmp/my input.json")));
        assert!(args.stdout);
    }

    #[test]
    fn trailing_args_are_accepted() {
        assert!(
            Args::try_parse_from(["json2toml", "input.json", "-o", "out.toml", "--stdout"]).is_ok()
        );
    }
}
