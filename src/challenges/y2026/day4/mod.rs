// cargo run -- 2026 4 example
// example output is 16

pub fn run1(input: &str) -> Option<String> {
    let splitted_input: Vec<&str> = input.split('\n').collect();
    let puzzle_input: Vec<Vec<char>> = splitted_input
        .iter()
        .map(|f| f.trim().chars().collect())
        .collect();

    let mut result = 0;

    // 1 compare every length of string until I find a pattern
    // 2 I treat every ? as the color on the same column
    // 3 I fill up the missing letters as if they also where ?
    // 4 count the pattern dffound

    for line in puzzle_input.iter() {
        let mut pattern = String::new();

        for p in 1..=line.len() {}

        println!(" pattern{:?}", pattern);
    }

    Some(result.to_string())
}

pub fn run2(input: &str) -> Option<String> {
    None
}
