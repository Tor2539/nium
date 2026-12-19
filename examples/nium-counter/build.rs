#![forbid(unsafe_code)]

use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=counter.nium");
    let source = fs::read_to_string("counter.nium").expect("read the Nium component source");
    let generated = nium_compiler::compile_source(&source).unwrap_or_else(|errors| {
        for error in errors {
            eprintln!(
                "counter.nium:{}:{}: {}: {}",
                error.span.line, error.span.column, error.code, error.message
            );
        }
        panic!("Nium component validation failed");
    });
    let destination =
        PathBuf::from(env::var_os("OUT_DIR").expect("Cargo OUT_DIR")).join("counter_generated.rs");
    fs::write(destination, generated).expect("write generated Nium Rust");
}
