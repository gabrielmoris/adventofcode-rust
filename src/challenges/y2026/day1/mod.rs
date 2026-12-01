// cargo run -- 2026 1 example
use std::collections::HashMap;

pub fn run1(input: &str) -> Option<String> {
    let lines: Vec<&str> = input.split('\n').collect();

    let mut counts: HashMap<u32, usize> = HashMap::new();

    for line in &lines {
        if let Ok(num) = line.trim().parse::<u32>() {
            *counts.entry(num).or_insert(0) += 1;
        }
    }

    let mut ranked: Vec<(u32, usize)> = counts.into_iter().collect();

    ranked.sort_by(|a, b| b.1.cmp(&a.1));

    let multiplication = ranked.iter().take(3).map(|(num, _)| num).product::<u32>();

    Some(multiplication.to_string())
}

pub fn run2(input: &str) -> Option<String> {
    // Implementation for part 2
    None
}
