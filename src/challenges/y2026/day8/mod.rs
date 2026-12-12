// cargo run -- 2026 8 example
// example output 1 is
// example output 2 is

pub fn run1(input: &str, _: bool) -> Option<String> {
    // I get the start and the length, and that would be the total of the string.
    // I make a loop from the number 1 and i start pushing the string with chars reversed until it finishes
    // I read from initial to end and

    let Seed {
        initial_string,
        password_start,
        password_length,
    } = Seed::new(input);

    let mut i = 1;
    let mut letters: Vec<char> = initial_string.chars().collect();

    while letters.len() < password_start + password_length - 1 {
        // from i possition i get i number of chars, reverse and push to the string
        // increment i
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
    None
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
