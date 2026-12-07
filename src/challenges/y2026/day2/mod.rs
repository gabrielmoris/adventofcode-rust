// cargo run -- 2026 2 example

pub fn run1(input: &str, _: bool) -> Option<String> {
    let pattern: Vec<char> = "roygbv".chars().collect();
    let splitted_input: Vec<&str> = input.split('\n').collect();
    let puzzle_input: Vec<char> = splitted_input[0].trim().chars().collect();

    let result = iterate_and_count(pattern, puzzle_input)?;

    Some(result)
}

pub fn run2(input: &str, _: bool) -> Option<String> {
    let pattern: Vec<char> = "roygbv".chars().collect();
    let splitted_input: Vec<&str> = input.split('\n').collect();
    let puzzle_input: Vec<char> = splitted_input[1].trim().chars().collect();
    let mut reordered_input: Vec<char> = Vec::new();

    for ch in pattern.iter().rev().cycle().skip(5).take(6) {
        println!("Processing character: {}", ch);
        let count = puzzle_input.iter().filter(|&c| c == ch).count();

        for _ in 0..count {
            reordered_input.push(*ch);
        }
    }

    let result = iterate_and_count(pattern, reordered_input)?;
    Some(result)
}

fn iterate_and_count(pattern: Vec<char>, input: Vec<char>) -> Option<String> {
    let mut solution = 0;

    let mut current_pos = 0;

    for &current_char in &input {
        let target_pos = pattern.iter().position(|&c| c == current_char)?;

        let mut steps = 0;

        loop {
            current_pos = (current_pos + 1) % pattern.len();
            steps += 1;
            if current_pos == target_pos {
                break;
            }
        }

        solution += steps;
        current_pos = target_pos;
    }

    Some(solution.to_string())
}
