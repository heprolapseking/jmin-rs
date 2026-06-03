use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use jmin::minify_report;

const USAGE: &str = "usage: jmin <input.json> [--out <file>] [--stats]";

struct Options {
    input: PathBuf,
    out: Option<PathBuf>,
    stats: bool,
}

enum Failure {
    Usage(String),
    Io(String),
    Syntax(String),
}

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(code) => code,
        Err(Failure::Usage(message)) => {
            eprintln!("{message}");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
        Err(Failure::Io(message)) => {
            eprintln!("{message}");
            ExitCode::from(1)
        }
        Err(Failure::Syntax(message)) => {
            eprintln!("{message}");
            ExitCode::from(3)
        }
    }
}

fn run(args: Vec<String>) -> Result<ExitCode, Failure> {
    let options = parse_args(&args).map_err(Failure::Usage)?;
    let source = fs::read(&options.input)
        .map_err(|err| Failure::Io(format!("{}: {err}", options.input.display())))?;
    let (minified, report) = minify_report(&source)
        .map_err(|err| Failure::Syntax(format!("{}: {err}", options.input.display())))?;
    match &options.out {
        Some(path) => fs::write(path, &minified)
            .map_err(|err| Failure::Io(format!("{}: {err}", path.display())))?,
        None => io::stdout()
            .write_all(&minified)
            .map_err(|err| Failure::Io(err.to_string()))?,
    }
    if options.stats {
        eprintln!(
            "in {} B -> out {} B, {} tokens, saved {} B",
            report.input_bytes,
            report.output_bytes,
            report.tokens,
            report.saved_bytes()
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut input: Option<PathBuf> = None;
    let mut out: Option<PathBuf> = None;
    let mut stats = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--out" => {
                index += 1;
                let value = args.get(index).ok_or("--out needs a path")?;
                out = Some(PathBuf::from(value));
            }
            "--stats" => stats = true,
            other if other.starts_with('-') => return Err(format!("unknown flag {other}")),
            other => {
                if input.is_some() {
                    return Err(String::from("only one input file is supported"));
                }
                input = Some(PathBuf::from(other));
            }
        }
        index += 1;
    }
    let input = input.ok_or("missing input file")?;
    Ok(Options { input, out, stats })
}
