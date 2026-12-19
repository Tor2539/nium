#![forbid(unsafe_code)]
//! Nium semantic validation and Rust code generation.

mod codegen;
mod hir;

use nium_lang::{Diagnostic, parse_component};

/// Parse, validate and emit one Nium component as deterministic Rust source.
pub fn compile_source(source: &str) -> Result<String, Vec<Diagnostic>> {
    let component = parse_component(source)?;
    let typed = hir::validate(&component).map_err(|error| vec![error])?;
    Ok(codegen::generate(&typed))
}
