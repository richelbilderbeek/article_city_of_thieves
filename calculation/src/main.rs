use std::fs;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;

use calculation::calculation::LuckInFights;
use calculation::character::{Character, create_all_characters};
use calculation::game::Game;
use calculation::results::{
    JUNCTION, create_characters_csv, create_potions_csv, create_streets_csv, measure,
};
use calculation::strategy::{StrategyWriter, write_characters};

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

const USAGE: &str = "usage:
  calculation [game folder] [results folder]
  calculation --strategy [game folder] [strategy folder] [part] [number of parts]
  calculation --check [game folder]

Start with --without-luck-in-fights to never use luck in fights,
which is only for when the calculation takes too long or needs too much memory

--check only checks if the chapters can be read, which calculates nothing";

fn run() -> Result<(), String> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let (luck_in_fights, arguments) = match arguments.as_slice() {
        ["--without-luck-in-fights", others @ ..] => (LuckInFights::NeverUsed, others),
        all => (LuckInFights::Allowed, all),
    };
    match arguments {
        ["--strategy", game_folder, strategy_folder, part, n_parts] => {
            let parse = |s: &str| s.parse::<usize>().map_err(|e| format!("'{s}': {e}"));
            save_strategy(
                &read_game(game_folder)?,
                luck_in_fights,
                Path::new(strategy_folder),
                parse(part)?,
                parse(n_parts)?,
            )
        }
        // This is allowed for the actual game, as nothing is calculated
        ["--check", game_folder] => {
            let game = Game::read(Path::new(game_folder))?;
            println!("All {} chapters can be read", game.chapters.len());
            Ok(())
        }
        [game_folder, results_folder] => save_results(
            &read_game(game_folder)?,
            luck_in_fights,
            Path::new(results_folder),
        ),
        _ => Err(USAGE.to_string()),
    }
}

fn read_game(folder: &str) -> Result<Game, String> {
    let folder = Path::new(folder);
    check_is_allowed(count_chapters(folder)?)?;
    Game::read(folder)
}

fn save_results(game: &Game, luck_in_fights: LuckInFights, folder: &Path) -> Result<(), String> {
    let measurements = measure(game, luck_in_fights);
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    for (filename, csv) in [
        ("characters.csv", create_characters_csv(&measurements)),
        ("potions.csv", create_potions_csv(&measurements)),
        ("streets.csv", create_streets_csv(&measurements)),
    ] {
        let path = folder.join(filename);
        fs::write(&path, csv).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

/// The characters of a part, with their seeds.
/// The seed is the index of the character, starting at 1.
fn characters_of_part(part: usize, n_parts: usize) -> Result<Vec<(usize, Character)>, String> {
    if !(1..=n_parts).contains(&part) {
        return Err(format!(
            "the part must be from 1 to and including {n_parts}"
        ));
    }
    let characters: Vec<(usize, Character)> = (1..).zip(create_all_characters()).collect();
    let n = characters.len();
    Ok(characters[(part - 1) * n / n_parts..part * n / n_parts].to_vec())
}

/// Save the best choices of some characters, in the format of the computer game.
/// As the files of all characters together are big, these are split up in parts.
fn save_strategy(
    game: &Game,
    luck_in_fights: LuckInFights,
    folder: &Path,
    part: usize,
    n_parts: usize,
) -> Result<(), String> {
    let characters = characters_of_part(part, n_parts)?;
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let create = |filename: &str| {
        let path = folder.join(filename);
        fs::File::create(&path)
            .map(BufWriter::new)
            .map_err(|e| format!("{}: {e}", path.display()))
    };
    let mut output = create("characters.csv")?;
    write_characters(&characters, &mut output)
        .and_then(|()| output.flush())
        .map_err(|e| e.to_string())?;

    let mut output = create("strategy.csv")?;
    let mut writer = StrategyWriter::new(game, JUNCTION, luck_in_fights, &mut output)
        .map_err(|e| e.to_string())?;
    let mut chances = String::from("condition,skill,luck,potion,p_win\n");
    for (_, c) in &characters {
        let p_win = writer.write(c).map_err(|e| e.to_string())?;
        let potion = c.potion.name();
        chances += &format!(
            "{},{},{},{potion},{p_win:.12}\n",
            c.condition, c.skill, c.luck
        );
    }
    drop(writer);
    output.flush().map_err(|e| e.to_string())?;
    fs::write(folder.join("chances.csv"), chances).map_err(|e| e.to_string())
}

/// The calculation follows each story to its end, which needs a lot of stack memory.
/// Only the memory that is used, is taken.
const STACK_SIZE: usize = 4 << 30;

fn main() -> ExitCode {
    let result = std::thread::Builder::new()
        .stack_size(STACK_SIZE)
        .spawn(run)
        .map_err(|e| e.to_string())
        .and_then(|thread| {
            thread
                .join()
                .unwrap_or_else(|_| Err("the calculation has crashed".to_string()))
        });
    match result {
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

    #[test]
    fn each_character_is_in_one_part_with_its_own_seed() {
        for n_parts in [1, 7, 99] {
            let seeds: Vec<usize> = (1..=n_parts)
                .flat_map(|part| characters_of_part(part, n_parts).unwrap())
                .map(|(seed, _)| seed)
                .collect();
            assert_eq!(seeds, (1..=1188).collect::<Vec<usize>>());
        }
        assert!(characters_of_part(0, 7).is_err());
        assert!(characters_of_part(8, 7).is_err());
    }
}
