// cargo run -- 2026 4 example
// example output is 16

pub fn run1(input: &str) -> Option<String> {
    let puzzle_input: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect();

    let mut result = 0;

    for line in puzzle_input.iter() {
        for column_index in 1..=line.len() {
            let mut slots: Vec<Option<char>> = vec![None; column_index];
            let mut fits = true;

            for (char_index, &ch) in line.iter().enumerate() {
                if ch == '?' {
                    continue;
                }

                let current_slot = slots[char_index % column_index];

                if current_slot.is_none() {
                    slots[char_index % column_index] = Some(ch);
                } else if current_slot != Some(ch) {
                    fits = false;
                    break;
                }
            }

            if fits {
                result += column_index;
                break;
            }
        }
    }

    Some(result.to_string())
}

pub fn run2(input: &str) -> Option<String> {
    None
}
