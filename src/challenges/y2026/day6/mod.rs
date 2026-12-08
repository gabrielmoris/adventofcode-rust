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
    let coordinates_example = HashMap::from([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]);
    let coordinates_input = HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);

    let coordinates = if is_example {
        coordinates_example
    } else {
        coordinates_input
    };

    let wanted = if is_example { 7 } else { 2026 };

    // I create a grid, then try to find coords of the given coordinates and if not I created the grid again from other corner until I get the proper position

    for (&corner, neighbors) in &lights_with_connections {
        if neighbors.len() != 2 {
            continue;
        }

        for &first in neighbors {
            let grid = create_grid(&lights_with_connections, corner, first);

            let (row1, col1) = position_of(&grid, 1);
            let (x1, y1) = coordinates[&1];
            let shift = (x1 - row1, y1 - col1);

            let (row2, col2) = position_of(&grid, 2);
            let (row3, col3) = position_of(&grid, 3);
            if (row2 + shift.0, col2 + shift.1) == coordinates[&2]
                && (row3 + shift.0, col3 + shift.1) == coordinates[&3]
            {
                let (row, col) = position_of(&grid, wanted);
                return Some(format!("{},{}", row + shift.0, col + shift.1));
            }
        }
    }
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

pub type Coord = (i32, i32);

fn create_grid(lights: &HashMap<u32, HashSet<u32>>, corner: u32, first: u32) -> Vec<Vec<u32>> {
    let size = (lights.len() as f64).sqrt() as usize;
    let mut grid: Vec<Vec<u32>> = vec![vec![0; size]; size];
    let mut placed_ligths: HashSet<u32> = HashSet::new();

    grid[0][0] = corner;
    placed_ligths.insert(corner);
    grid[0][1] = first;
    placed_ligths.insert(first);

    // Then fill the first row
    for col in 2..size {
        let prev = grid[0][col - 1];
        let next = *lights[&prev]
            .iter()
            .find(|&light| !placed_ligths.contains(light) && lights[light].len() < 4)
            .unwrap();
        grid[0][col] = next;
        placed_ligths.insert(next);
    }

    // Next rows
    for row in 1..size {
        for col in 0..size {
            let above = grid[row - 1][col];
            let next = *lights[&above]
                .iter()
                .find(|&light| !placed_ligths.contains(light))
                .unwrap();
            grid[row][col] = next;
            placed_ligths.insert(next);
        }
    }

    grid
}

fn position_of(grid: &Vec<Vec<u32>>, light: u32) -> Coord {
    for (row, line) in grid.iter().enumerate() {
        for (col, &id) in line.iter().enumerate() {
            if id == light {
                return (row as i32, col as i32);
            }
        }
    }
    panic!("light {light} is not in the grid");
}
