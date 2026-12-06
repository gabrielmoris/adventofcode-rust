// cargo run -- 2026 6 example
// example output 1 is
// example output 2 is
use std::collections::{HashMap, HashSet};

pub fn run1(input: &str) -> Option<String> {
    let mut lights_with_connections = get_connections(input);

    while lights_with_connections.len() > 1 {
        let mut external_lights: Vec<u32> = Vec::new();

        for (&light, neighbors) in &lights_with_connections {
            if neighbors.len() < 4 {
                external_lights.push(light);
            }
        }

        for external_light in &external_lights {
            lights_with_connections.remove(&external_light);
        }

        for neighbors in lights_with_connections.values_mut() {
            for removed in &external_lights {
                neighbors.remove(removed);
            }
        }
    }

    let middle = lights_with_connections.keys().next()?;
    Some(middle.to_string())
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
