use std::{env, fs};

use crate::day1::DayOne;

mod day1;

trait DaySolution {
    fn new(lines: Vec<String>) -> Self;
    fn part_one(&mut self) -> i32;
    fn part_two(&mut self) -> i32;
}

fn main() -> Result<(), &'static str> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 || args.len() > 4 {
        return Err("invalid args");
    }

    let day = args[1].parse::<i32>().unwrap();
    let part = args[2].parse::<i32>().unwrap();

    let file_type = if args.len() == 4 { "test" } else { "input" };

    let lines: Vec<String> = fs::read_to_string(format!("./inputs/.{}.day{}", file_type, day))
        .expect("failed to read input file")
        .lines()
        .map(|line| line.to_string())
        .collect();

    let solver = match day {
        1 => Some(DayOne::new(lines)),
        _ => None,
    };

    if let Some(mut solver) = solver {
        let result = match part {
            1 => solver.part_one(),
            2 => solver.part_two(),
            _ => 0,
        };

        println!("{}", result);

        return Ok(());
    }

    Err("no solver found")
}
