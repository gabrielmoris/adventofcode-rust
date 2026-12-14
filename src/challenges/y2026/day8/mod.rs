// cargo run -- 2026 8 example
// example output 1 is
// example output 2 is

pub fn run1(input: &str, _: bool) -> Option<String> {
    let Seed {
        initial_string,
        password_start,
        password_length,
    } = Seed::new(input);

    let mut i = 1;
    let mut letters: Vec<char> = initial_string.chars().collect();

    while letters.len() < password_start + password_length - 1 {
        let sliced_leters: Vec<char> = letters[i - 1..i - 1 + i].iter().rev().cloned().collect();
        letters.extend(sliced_leters);
        i += 1
    }

    let password: String = letters[password_start - 1..password_start - 1 + password_length]
        .iter()
        .collect();

    Some(password)
}

pub fn run2(input: &str, _: bool) -> Option<String> {
    // Need to improve performance since the calculations ascend until 100000000000000
    None
}

fn letter_at(seed: &Vec<char>, mut position: usize) -> char {
    while position >= seed.len() {
        // 1. find the step n that wrote this position
        // 2. position = the index it was copied from
    }
    seed[position]
}

#[derive(Debug)]
struct Seed {
    initial_string: String,
    password_start: usize,
    password_length: usize,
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
                .parse::<usize>()
                .expect("invalid password_start"),
            password_length: commands[2][1]
                .parse::<usize>()
                .expect("invalid password_length"),
        }
    }
}
