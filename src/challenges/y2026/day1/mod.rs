// cargo run -- 2026 1 example
use std::collections::HashMap;

pub fn run1(input: &str, _: bool) -> Option<String> {
    let mut ranked = get_counted_items(input);

    ranked.sort_by(|a, b| b.1.cmp(&a.1));

    let multiplication = ranked.iter().take(3).map(|(num, _)| num).product::<u32>();

    Some(multiplication.to_string())
}

pub fn run2(input: &str, _: bool) -> Option<String> {
    let mut ranked = get_counted_items(input);
    ranked.sort_by(|a, b| a.1.cmp(&b.1));
    let multiplication = ranked.iter().take(3).map(|(num, _)| num).product::<u32>();

    Some(multiplication.to_string())
}

fn get_counted_items(input: &str) -> Vec<(u32, usize)> {
    let lines: Vec<&str> = input.split('\n').collect();

    let mut counts: HashMap<u32, usize> = HashMap::new();

    for line in &lines {
        if let Ok(num) = line.trim().parse::<u32>() {
            *counts.entry(num).or_insert(0) += 1;
        }
    }

    counts.into_iter().collect()
}
