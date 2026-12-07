use std::env;
use std::fs;
use std::io::{self, Write};
mod solutions {
    include!(concat!(env!("OUT_DIR"), "/solutions.rs"));
}

fn main() {
    println!("Welcome to the advent of code!");
    let mut args = env::args().skip(1);

    let year = args
        .next()
        .unwrap_or_else(|| ask("Enter the year"))
        .parse::<u32>()
        .unwrap_or_else(|err| {
            eprintln!("Please write a valid year (for example 2026): {}", err);
            std::process::exit(1);
        });

    let day = args
        .next()
        .unwrap_or_else(|| ask("Enter the day of the challenge (1,2,3...)"))
        .parse::<u32>()
        .unwrap_or_else(|err| {
            eprintln!("Please write a valid day (for example 1): {}", err);
            std::process::exit(1);
        });

    let part = match args
        .next()
        .unwrap_or_else(|| ask("You want the example or the real input? (example/empty)"))
    {
        s if s == "example" => "example.txt",
        s if s == "" || s == "." => "input.txt",
        _ => {
            eprintln!("Please write either 'example' or keep the input empty for the real input.");
            std::process::exit(1);
        }
    };

    let path_input = format!(
        "{}/src/challenges/y{}/day{}/{}",
        env!("CARGO_MANIFEST_DIR"),
        year,
        day,
        part
    );

    let content = fs::read_to_string(&path_input).unwrap_or_else(|err| {
        eprintln!("Could not read the file at {}: {}", path_input, err);
        std::process::exit(1);
    });

    let (run1, run2) = solutions::find(year, day).unwrap_or_else(|| {
        eprintln!("There is no solution yet for {} day {}", year, day);
        std::process::exit(1);
    });

    let result1 = run1(&content, part == "example.txt");
    let result2 = run2(&content, part == "example.txt");

    match result1 {
        Some(val) => println!("Result 1: {}", val),
        None => println!("Result 1: not implemented yet"),
    }
    match result2 {
        Some(val) => println!("Result 2: {}", val),
        None => println!("Result 2: not implemented yet"),
    }
}

fn ask(question: &str) -> String {
    print!("{}: ", question);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}
