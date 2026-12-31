//! Calculates the outcome of a fight against 1, 2 or 3 monsters, that are fought one by one.
//!
//! This is a stub: the calculation is not written yet.
//!
//! Usage, for example for the two moon dogs of chapter 217:
//!
//!   cargo run --release --bin calculate_outcome -- 9 9 2 10 7 2
//!
//! Each monster has 3 arguments: its skill, condition and attack damage

use std::process::ExitCode;

fn main() -> ExitCode {
    let n_arguments = std::env::args().skip(1).count();
    if ![3, 6, 9].contains(&n_arguments) {
        eprintln!("Give 3, 6 or 9 numbers: the skill, condition and attack damage per monster");
        return ExitCode::FAILURE;
    }
    eprintln!("This is a stub: the outcome is not calculated yet");
    ExitCode::FAILURE
}
