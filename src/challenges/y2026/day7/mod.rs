// cargo run -- 2026 7 example
// example output 1 is 10185,13797
// example output 2 is
use std::collections::HashMap;

pub fn run1(input: &str, _: bool) -> Option<String> {
    let commands = process_input(input);

    let shovel_possition = locate(&commands, "SHOVEL");

    let formatted_shovel_location = format!("{},{}", shovel_possition.0, shovel_possition.1);

    Some(formatted_shovel_location)
}

pub fn run2(input: &str, _: bool) -> Option<String> {
    None
}

#[derive(Debug)]
enum Rule {
    At(i64, i64),
    From(i64, i64, String),
    Between(String, String),
}

fn process_input(input: &str) -> HashMap<String, Rule> {
    let lines: Vec<&str> = input.lines().collect();
    let mut processed_commands: HashMap<String, Rule> = HashMap::new();

    for line in lines {
        let parts: Vec<&str> = line.split_whitespace().collect();

        match parts.as_slice() {
            [name, "is", "at", position] => {
                let (x, y) = pair(position);
                processed_commands.insert(name.to_string(), Rule::At(x, y));
            }
            [name, "is", "between", a, "and", b] => {
                processed_commands.insert(
                    name.to_string(),
                    Rule::Between(a.to_string(), b.to_string()),
                );
            }
            [name, "is", step, "from", start] => {
                let (dx, dy) = pair(step);
                processed_commands.insert(name.to_string(), Rule::From(dx, dy, start.to_string()));
            }
            _ => panic!("I don't understand this line: {line}"),
        }
    }

    processed_commands
}

fn pair(text: &str) -> (i64, i64) {
    let (x, y) = text.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

fn locate(commands: &HashMap<String, Rule>, target: &str) -> (i64, i64) {
    match &commands[target] {
        Rule::At(x, y) => (*x, *y),
        Rule::From(dx, dy, start) => {
            let (start_x, start_y) = locate(commands, start);
            (dx + start_x, dy + start_y)
        }
        Rule::Between(a, b) => {
            let (a_x, a_y) = locate(commands, a);
            let (b_x, b_y) = locate(commands, b);
            ((a_x + b_x) / 2, (a_y + b_y) / 2)
        }
    }
}
