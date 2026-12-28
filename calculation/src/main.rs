use std::fs;
use std::path::Path;
use std::process::ExitCode;

use calculation::game::Game;
use calculation::results::{
    create_characters_csv, create_potions_csv, create_streets_csv, measure,
};

/// The paper describes that nothing is calculated about the actual game
/// before the first phase of the paper is finished.
const IS_PAPER_READY: bool = false;

/// The example games have only a few chapters, the actual game has more than 400.
const MAX_CHAPTERS_OF_EXAMPLE_GAME: usize = 20;

fn check_is_allowed(n_chapters: usize) -> Result<(), String> {
    if n_chapters > MAX_CHAPTERS_OF_EXAMPLE_GAME && !IS_PAPER_READY {
        return Err(format!(
            "this game has {n_chapters} chapters, hence it is not an example game. \
             Nothing is calculated about the actual game before the first phase of the paper is finished"
        ));
    }
    Ok(())
}

/// Count the chapter files, without reading these.
fn count_chapters(folder: &Path) -> Result<usize, String> {
    let files = fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    Ok(files
        .flatten()
        .filter(|file| {
            let path = file.path();
            path.extension().is_some_and(|extension| extension == "txt")
                && path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .is_some_and(|stem| stem.parse::<usize>().is_ok())
        })
        .count())
}

fn run() -> Result<(), String> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [game_folder, results_folder] = arguments.as_slice() else {
        return Err("usage: calculation [game folder] [results folder]".to_string());
    };
    let game_folder = Path::new(game_folder);
    let results_folder = Path::new(results_folder);
    check_is_allowed(count_chapters(game_folder)?)?;
    let game = Game::read(game_folder)?;
    let measurements = measure(&game);

    fs::create_dir_all(results_folder).map_err(|e| e.to_string())?;
    for (filename, csv) in [
        ("characters.csv", create_characters_csv(&measurements)),
        ("potions.csv", create_potions_csv(&measurements)),
        ("streets.csv", create_streets_csv(&measurements)),
    ] {
        let path = results_folder.join(filename);
        fs::write(&path, csv).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("Error: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_actual_game_is_refused_before_the_paper_is_ready() {
        assert!(check_is_allowed(9).is_ok());
        assert_eq!(check_is_allowed(424).is_ok(), IS_PAPER_READY);
    }
}
