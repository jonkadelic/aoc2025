use std::{fs::File, io::Read, path::{Path, PathBuf}};

use owo_colors::OwoColorize;

mod day_1;
mod day_2;

#[derive(Clone)]
pub struct Puzzle {
    puzzle: fn(input: &[&str]) -> String,
    example_result: &'static str,
}
impl Puzzle {
    pub const fn new(
        puzzle: fn(input: &[&str]) -> String,
        example_result: &'static str,
    ) -> Self {
        Self {
            puzzle,
            example_result,
        }
    }
}

const DUMMY_PUZZLE: Puzzle = Puzzle::new(
    |_| todo!(),
    "",
);

#[derive(Clone)]
pub struct Day {
    p1: Puzzle,
    p2: Puzzle,
}
impl Day {
    pub const fn new(
        p1: Puzzle,
        p2: Puzzle,
    ) -> Self {
        Self {
            p1,
            p2,
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        println!("{}", "Please specify only the day number and puzzle number to run.".red().bold());
        return;
    }

    if let Ok(day) = usize::from_str_radix(&args[1], 10) {
        if day < 1 || (day - 1) >= DAYS.len() {
            println!("{}", "Please specify a valid day number.".red().bold());
            return;
        }

        if let Ok(puzzle) = usize::from_str_radix(&args[2], 10) {
            if puzzle < 1 || puzzle > 2 {
                println!("{}", "Please specify a valid puzzle number.".red().bold());
                return;
            }

            println!("{}", format_args!("Running puzzles for day {}...", day).on_bright_white());

            let root_path = PathBuf::from("puzzles");
            let day_path = root_path.join(format!("day{}", day));
            let p_ex_path = day_path.join("puzzle.ex.txt");
            let p_path = day_path.join("puzzle.txt");

            let p_ex_txt = read_to_string(p_ex_path);
            let p_ex_txt: Vec<&str> = p_ex_txt.lines().collect();
            let p_txt = read_to_string(p_path);
            let p_txt: Vec<&str> = p_txt.lines().collect();

            let puzzle = if puzzle == 1 {
                &DAYS[day - 1].p1
            } else {
                &DAYS[day - 1].p2
            };

            let p_ex_result = (puzzle.puzzle)(&p_ex_txt);
            if p_ex_result == puzzle.example_result {
                println!("The example puzzle {}.", "passed".green().bold());
            } else {
                println!("The example puzzle {}. ({} != {})", "failed".red().bold(), p_ex_result, puzzle.example_result);
            }

            let p_result = (puzzle.puzzle)(&p_txt);
            println!("The real puzzle resolved to {}.", p_result.yellow().bold());
        } else {
            println!("{}", "Please specify a valid puzzle number.".red());
            return;
        }
    } else {
        println!("{}", "Please specify a valid day number.".red());
        return;
    }
}

fn read_to_string(path: impl AsRef<Path>) -> String {
    let mut file = File::open(path.as_ref()).expect(&format!("File {:?} should exist.", path.as_ref()));
    let mut str = String::new();
    file.read_to_string(&mut str).expect("File should be readable.");
    str
}

const DAYS: &'static [Day] = &[
    Day::new(
        Puzzle::new(
            day_1::puzzle_1,
            "3",
        ),
        Puzzle::new(
            day_1::puzzle_2,
            "6",
        ),
    ),
    Day::new(
        Puzzle::new(
            day_2::puzzle_1,
            "1227775554",
        ),
        Puzzle::new(
            day_2::puzzle_2,
            "4174379265"
        )
    )
];
