//! `b32` encodes and decodes RFC 4648 base32 payloads.

mod codec;
mod error;

use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::process::ExitCode;

const USAGE: &str = "\
usage: b32 <encode|decode> [options] [file]

options:
  --no-padding   omit '=' when encoding, accept unpadded input when decoding
  --out <path>   write the result to <path> instead of standard output
  -h, --help     print this message

The file argument defaults to '-' for standard input.";

/// Operation requested on the command line.
enum Command {
    Encode,
    Decode,
}

/// Parsed command line state.
struct Options {
    command: Command,
    input: String,
    output: Option<String>,
    padding: bool,
}

fn parse_args(args: &[String]) -> Result<Option<Options>, String> {
    let mut command = None;
    let mut input = String::from("-");
    let mut output = None;
    let mut padding = true;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "-h" | "--help" => return Ok(None),
            "--no-padding" => padding = false,
            "--out" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| String::from("--out needs a path"))?;
                output = Some(value.clone());
            }
            "encode" | "decode" if command.is_none() => {
                command = Some(if args[index] == "encode" {
                    Command::Encode
                } else {
                    Command::Decode
                });
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("unknown option {}", other));
            }
            other => input = String::from(other),
        }
        index += 1;
    }
    match command {
        Some(command) => Ok(Some(Options {
            command,
            input,
            output,
            padding,
        })),
        None => Err(String::from("expected encode or decode")),
    }
}

fn read_input(path: &str) -> io::Result<Vec<u8>> {
    if path == "-" {
        let mut buffer = Vec::new();
        io::stdin().read_to_end(&mut buffer)?;
        Ok(buffer)
    } else {
        fs::read(path)
    }
}

fn write_output(path: Option<&str>, data: &[u8]) -> io::Result<()> {
    match path {
        Some(path) => fs::write(path, data),
        None => {
            let stdout = io::stdout();
            let mut handle = stdout.lock();
            handle.write_all(data)?;
            handle.flush()
        }
    }
}

fn run(options: &Options) -> Result<(), Box<dyn std::error::Error>> {
    let input = read_input(&options.input)?;
    match options.command {
        Command::Encode => {
            let mut text = codec::encode(&input, options.padding);
            text.push('\n');
            write_output(options.output.as_deref(), text.as_bytes())?;
        }
        Command::Decode => {
            let text = String::from_utf8(input)
                .map_err(|_| "input is not valid UTF-8")?;
            let bytes = codec::decode(&text, options.padding)?;
            write_output(options.output.as_deref(), &bytes)?;
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(None) => {
            println!("{}", USAGE);
            ExitCode::SUCCESS
        }
        Ok(Some(options)) => match run(&options) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("b32: {}", error);
                ExitCode::FAILURE
            }
        },
        Err(message) => {
            eprintln!("b32: {}\n\n{}", message, USAGE);
            ExitCode::from(2)
        }
    }
}
