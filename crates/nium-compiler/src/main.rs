#![forbid(unsafe_code)]

use std::{env, ffi::OsString, fs, path::PathBuf};

use nium_compiler::compile_source;

fn main() {
    std::process::exit(run());
}

fn run() -> i32 {
    let options = match options(env::args_os().skip(1)) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("{message}\nUsage: niumc <input.nium> [--emit <output.rs>]");
            return 2;
        }
    };
    let source = match fs::read_to_string(&options.input) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("niumc: cannot read {}: {error}", options.input.display());
            return 1;
        }
    };
    match compile_source(&source) {
        Ok(generated) => {
            if let Some(destination) = options.emit {
                if let Err(error) = fs::write(&destination, generated) {
                    eprintln!("niumc: cannot write {}: {error}", destination.display());
                    return 1;
                }
            }
            0
        }
        Err(errors) => {
            for error in errors {
                eprintln!(
                    "{}:{}:{}: {}: {}",
                    options.input.display(),
                    error.span.line,
                    error.span.column,
                    error.code,
                    error.message,
                );
            }
            2
        }
    }
}

struct Options {
    input: PathBuf,
    emit: Option<PathBuf>,
}

fn options(arguments: impl Iterator<Item = OsString>) -> Result<Options, String> {
    let mut arguments = arguments;
    let input = arguments
        .next()
        .map(PathBuf::from)
        .ok_or_else(|| "missing input file".to_owned())?;
    let Some(mode) = arguments.next() else {
        return Ok(Options { input, emit: None });
    };
    if mode != "--emit" {
        return Err(format!("unexpected argument {mode:?}"));
    }
    let output = arguments
        .next()
        .map(PathBuf::from)
        .ok_or_else(|| "--emit requires a destination".to_owned())?;
    if arguments.next().is_some() {
        return Err("too many arguments".to_owned());
    }
    Ok(Options {
        input,
        emit: Some(output),
    })
}
