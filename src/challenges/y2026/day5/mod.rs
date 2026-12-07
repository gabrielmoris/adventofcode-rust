// cargo run -- 2026 5 example
// example output 1 is 4268
// example output 2 is 35332647
use std::collections::HashSet;

pub fn run1(input: &str, _: bool) -> Option<String> {
    let mut results: HashSet<u64> = HashSet::new();
    let instructions = extract_bracketed(input);

    results.insert(0);

    for first_button in &instructions {
        let v1 = press(0, first_button);
        results.insert(v1);

        for second_button in &instructions {
            let v2 = press(v1, second_button);
            results.insert(v2);

            for third_button in &instructions {
                let v3 = press(v2, third_button);
                results.insert(v3);
            }
        }
    }

    let total: u64 = results.iter().sum();
    Some(total.to_string())
}

pub fn run2(input: &str, _: bool) -> Option<String> {
    let instructions = extract_bracketed(input);
    let mut results: HashSet<u64> = HashSet::from([0]);
    let mut found_new = true;

    while found_new {
        let mut new_numbers: Vec<u64> = Vec::new();
        for &value in &results {
            for button in &instructions {
                let new_value = press(value, button);
                if new_value <= 9999 && !results.contains(&new_value) {
                    new_numbers.push(new_value);
                }
            }
        }
        found_new = !new_numbers.is_empty();
        results.extend(new_numbers);
    }

    let total: u64 = results.iter().sum();
    Some(total.to_string())
}

fn extract_bracketed(input: &str) -> Vec<&str> {
    let mut extracted = Vec::new();
    let mut start = None;

    for (i, char) in input.char_indices() {
        match char {
            '[' => {
                if start.is_none() {
                    start = Some(i + char.len_utf8());
                }
            }
            ']' => {
                if let Some(s) = start.take() {
                    extracted.push(&input[s..i]);
                }
            }
            _ => {}
        }
    }

    extracted
}

fn press(value: u64, button: &str) -> u64 {
    if button == "oct" {
        let octal_text = format!("{:o}", value); // Rust can calculate the octal for me doing :o. Great!
        octal_text.parse::<u64>().unwrap()
    } else if button == "bksp" {
        let mut formatted = format!("{}", value);
        formatted.pop();
        formatted.parse::<u64>().unwrap_or(0)
    } else if let Some(n) = button.strip_prefix('*') {
        let number: u64 = n.parse().unwrap();
        value * number
    } else if let Some(n) = button.strip_prefix('/') {
        let number: u64 = n.parse().unwrap();
        value / number
    } else if let Some((a, b)) = button.split_once("->") {
        let formatted = format!("{}", value);
        formatted.replace(a, b).parse::<u64>().unwrap()
    } else {
        let glued = format!("{}{}", value, button);
        glued.parse::<u64>().unwrap()
    }
}
