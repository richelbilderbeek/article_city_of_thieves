//! Tests the script that calculates the outcome of an encounter, as a user runs it.

use std::process::{Command, Output};

fn run(arguments: &[&str], folder: &std::path::Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_calculate_outcome"))
        .args(arguments)
        .current_dir(folder)
        .output()
        .unwrap()
}

#[test]
fn the_file_is_named_after_the_arguments() {
    let folder = std::env::temp_dir().join(format!("calculate_outcome_{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let output = run(&["4", "5", "2"], &folder);
    assert!(output.status.success());
    assert_eq!(output.stdout, b"Created 4_5_2.csv\n");
    let table = std::fs::read_to_string(folder.join("4_5_2.csv")).unwrap();
    assert!(table.starts_with("start_skill,start_condition,p,end_skill,end_condition\n1,1,"));
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn an_error_is_shown_for_other_arguments() {
    let output = run(&["4", "5"], &std::env::temp_dir());
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .starts_with("Error: give 3, 6 or 9 numbers")
    );
}
