use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};
use std::process::ExitCode;

use clap::Parser;
use cli_head::{HeadMode, head_stream};

#[derive(Parser, Debug)]
#[command(
    name = "cli-head",
    version,
    about = "Output the first part of files or standard input"
)]
struct Cli {
    /// Print the first NUM lines instead of the first 10
    #[arg(
        short = 'n',
        long = "lines",
        default_value_t = 10,
        conflicts_with = "bytes"
    )]
    lines: u64,

    /// Print the first NUM bytes of each file
    #[arg(short = 'c', long = "bytes")]
    bytes: Option<u64>,

    /// Never print headers giving file names
    #[arg(short = 'q', long = "quiet")]
    quiet: bool,

    /// Always print headers giving file names
    #[arg(short = 'v', long = "verbose")]
    verbose: bool,

    /// Input files (reads stdin when omitted or '-')
    files: Vec<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let mode = match cli.bytes {
        Some(b) => HeadMode::Bytes(b),
        None => HeadMode::Lines(cli.lines),
    };

    let inputs: Vec<String> = if cli.files.is_empty() {
        vec!["-".to_string()]
    } else {
        cli.files
    };

    let show_headers = if cli.quiet {
        false
    } else {
        cli.verbose || inputs.len() > 1
    };

    let stdout = io::stdout();
    let mut writer = BufWriter::new(stdout.lock());
    let mut had_error = false;
    let mut printed_any = false;

    for path in &inputs {
        let display_name = if path == "-" {
            "standard input"
        } else {
            path.as_str()
        };
        let res = if path == "-" {
            if show_headers {
                let prefix = if printed_any { "\n" } else { "" };
                let _ = writeln!(writer, "{prefix}==> {display_name} <==");
            }
            printed_any = true;
            let stdin = io::stdin();
            head_stream(stdin.lock(), &mut writer, mode)
        } else {
            File::open(path).and_then(|f| {
                if show_headers {
                    let prefix = if printed_any { "\n" } else { "" };
                    writeln!(writer, "{prefix}==> {display_name} <==")?;
                }
                printed_any = true;
                head_stream(BufReader::new(f), &mut writer, mode)
            })
        };

        if let Err(err) = res {
            if err.kind() == io::ErrorKind::BrokenPipe {
                return ExitCode::SUCCESS;
            }
            eprintln!("cli-head: {path}: {err}");
            had_error = true;
        }
    }

    let _ = writer.flush();
    if had_error {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
