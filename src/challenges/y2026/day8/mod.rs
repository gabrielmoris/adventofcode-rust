// cargo run -- 2026 8 example
// example output 1 is
// example output 2 is

pub fn run1(input: &str, _: bool) -> Option<String> {
    // I get the start and the length, and that would be the total of the string.
    // I make a loop from the number 1 and i start pushing the string with chars reversed until it finishes
    // I read from initial to end and

    let seed = Seed::new(input);

    println!(
        "{:?} {:?} {:?}",
        seed.initial_string, seed.password_start, seed.password_length
    );
    None
}

pub fn run2(input: &str, example: bool) -> Option<String> {
    None
}

#[derive(Debug)]
struct Seed {
    initial_string: String,
    password_start: u16,
    password_length: u16,
}

impl Seed {
    pub fn new(input: &str) -> Self {
        let commands: Vec<Vec<&str>> = input
            .lines()
            .map(|line| line.split(": ").collect())
            .collect();

        Self {
            initial_string: commands[0][1].to_string(),
            password_start: commands[1][1]
                .parse::<u16>()
                .expect("invalid password_start"),
            password_length: commands[2][1]
                .parse::<u16>()
                .expect("invalid password_length"),
        }
    }
}
