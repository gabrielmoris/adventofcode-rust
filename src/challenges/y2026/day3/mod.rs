// cargo run -- 2026 3 example

pub fn run1(input: &str, _: bool) -> Option<String> {
    let mut count = 0;
    let double_dimension_forest = parse_input(input);

    let rows = double_dimension_forest.len();
    for (current_row, current_line) in double_dimension_forest.iter().enumerate() {
        let cols = current_line.len();

        for (current_col, &current_char) in current_line.iter().enumerate() {
            if current_char == "#" {
                let cols_remaining = cols - current_col - 1;
                let rows_remaining = rows - current_row - 1;
                let max_size = cols_remaining.min(rows_remaining);

                for expand in 1..=max_size {
                    let top_right = double_dimension_forest[current_row][current_col + expand];
                    let bottom_left = double_dimension_forest[current_row + expand][current_col];
                    let bottom_right =
                        double_dimension_forest[current_row + expand][current_col + expand];

                    if top_right == "#" && bottom_left == "#" && bottom_right == "#" {
                        count += 1;
                    }
                }
            }
        }
    }

    Some(count.to_string())
}

pub fn run2(input: &str, _: bool) -> Option<String> {
    let mut count = 0;
    let double_dimension_forest = parse_input(input);

    let rows = double_dimension_forest.len();
    for (current_row, current_line) in double_dimension_forest.iter().enumerate() {
        let cols = current_line.len();

        for current_col in 0..cols {
            let cols_remaining = cols - current_col - 1;
            let rows_remaining = rows - current_row - 1;
            let max_size = cols_remaining.min(rows_remaining);

            for expand in 1..=max_size {
                for rotate in 0..expand {
                    let top_left = double_dimension_forest[current_row][current_col + rotate];
                    let top_right =
                        double_dimension_forest[current_row + rotate][current_col + expand];
                    let bottom_left = double_dimension_forest[current_row + expand]
                        [current_col + expand - rotate];
                    let bottom_right =
                        double_dimension_forest[current_row + expand - rotate][current_col];
                    if top_left == "#"
                        && top_right == "#"
                        && bottom_left == "#"
                        && bottom_right == "#"
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    Some(count.to_string())
}

fn parse_input(input: &str) -> Vec<Vec<&str>> {
    let splitted_input: Vec<&str> = input.lines().collect();
    splitted_input
        .iter()
        .map(|line| line.split("").filter(|s| !s.is_empty()).collect())
        .collect()
}
