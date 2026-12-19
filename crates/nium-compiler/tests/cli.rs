#![forbid(unsafe_code)]

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn input(test_name: &str, contents: &str) -> (PathBuf, PathBuf) {
    let directory: PathBuf = std::env::temp_dir().join(format!(
        "nium-compiler-cli-{}-{test_name}",
        std::process::id()
    ));
    fs::create_dir_all(&directory).unwrap();
    let source = directory.join("counter.nium");
    fs::write(&source, contents).unwrap();
    (source, directory.join("generated.rs"))
}

#[test]
fn cli_emits_rust_from_a_nium_source_file() {
    let (source, generated) = input(
        "emit",
        "component Counter { state count: Int = 0 view { Text(count) } }",
    );
    let output = Command::new(env!("CARGO_BIN_EXE_niumc"))
        .arg(&source)
        .arg("--emit")
        .arg(&generated)
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        fs::read_to_string(generated)
            .unwrap()
            .contains("pub struct CounterState")
    );
}

#[test]
fn cli_reports_source_position_and_does_not_emit_invalid_code() {
    let (source, generated) = input("invalid", "component Bad { view { Text(\"unterminated) } }");
    let output = Command::new(env!("CARGO_BIN_EXE_niumc"))
        .arg(&source)
        .arg("--emit")
        .arg(&generated)
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert!(diagnostic.contains("E_UNTERMINATED_STRING"), "{diagnostic}");
    assert!(diagnostic.contains(":1:"), "{diagnostic}");
    assert!(!Path::new(&generated).exists());
}
