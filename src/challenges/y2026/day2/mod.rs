// cargo run -- 2026 2 example

pub fn run1(input: &str) -> Option<String> {
    let pattern: Vec<char> = "roygbv".chars().collect();

    let puzzle_input: Vec<char> = input.trim().chars().collect();

    let mut solution = 0;

    let mut current_pos = 0;

    for &current_char in &puzzle_input {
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

pub fn run2(input: &str) -> Option<String> {
    None
}
