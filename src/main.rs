use std::env;
use std::fs;
use std::io::{self, Write};
mod challenges;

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
        s if s == "" => "input.txt",
        _ => {
            eprintln!("Please write either 'example' or keep the input empty for the real input.");
            std::process::exit(1);
        }
    };

    let path = format!("src/challenges/y{}/day{}/{}", year, day, part);

    let content = fs::read_to_string(&path).unwrap_or_else(|err| {
        eprintln!("Could not read the file at {}: {}", path, err);
        std::process::exit(1);
    });

    let result = challenges::y2026::day1::run(&content);

    println!("You entered the path {}", path);
    println!("Result: {}", result);
}

fn ask(question: &str) -> String {
    print!("{}: ", question);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}
