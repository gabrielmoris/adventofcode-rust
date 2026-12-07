// cargo run -- 2026 6 example
// example output 1 is 6
// example output 2 is 12,22
use std::collections::{HashMap, HashSet};

pub fn run1(input: &str, _: bool) -> Option<String> {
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

pub fn run2(input: &str, is_example: bool) -> Option<String> {
    let lights_with_connections = get_connections(input);
    let coordinates_example = HashMap::from([(1, (11, 20)), (2, (10, 22)), (3, (2, 20))]);
    let coordinates_input = HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);

    let coordinates = if is_example {
        coordinates_example
    } else {
        coordinates_input
    };

    let grid = create_grid(lights_with_connections, coordinates);

    println!("{:?}", grid);

    // Light id 1 is in 47,30 (11,20 in example)
    // Light id 2 is in 29,59 (10,22 in example)
    // Light id 3 is in 56,35 (12,20 in example)

    // Last exercise is not usablein this case, I will need to create a grid,
    // put the lights in the double dimension Vec and then locate the light 2026 (in the example will be light 7)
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

pub type Coord = (u16, u16);

fn create_grid(
    input: HashMap<u32, HashSet<u32>>,
    coordinates: HashMap<u32, Coord>,
) -> Vec<Vec<u32>> {
    let grid: Vec<Vec<u32>> = Vec::new();
    let _ = (input, coordinates);

    grid
}
