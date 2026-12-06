// cargo run -- 2026 6 example
// example output 1 is
// example output 2 is
use std::collections::{HashMap, HashSet};

pub fn run1(input: &str) -> Option<String> {
    let ligths_with_connections = get_connections(input);
    let external_lights: Vec<u32> = Vec::new();

    // 1. save in a vector "external_lights" all external lights (less than 4 connections)
    // 2. remove the main lights from the ligths_with_connections
    // 3. remove the removed main lights in the connections from other lights on ligths_with_connections
    // 4. keep doing it until only one entry is on the ligths_with_connections

    while ligths_with_connections.len() > 1 {}

    None
}

pub fn run2(input: &str) -> Option<String> {
    None
}

fn get_connections(input: &str) -> HashMap<u32, HashSet<u32>> {
    let mut connections: HashMap<u32, HashSet<u32>> = HashMap::new();
    for line in input.lines() {
        let (light, others) = line.split_once('-').unwrap();
        let light: u32 = light.parse().unwrap();

        for other in others.split(',') {
            let other: u32 = other.parse().unwrap();

            // both ways: 5 knows 7, and 7 knows 5
            connections.entry(light).or_default().insert(other);
            connections.entry(other).or_default().insert(light);
        }
    }
    connections
}
