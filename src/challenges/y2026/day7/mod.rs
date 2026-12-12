// cargo run -- 2026 7 example
// example output 1 is 10185,13797
// example output 2 is
use std::collections::HashMap;

pub fn run1(input: &str, _: bool) -> Option<String> {
    let commands = process_input(input);

    let shovel_possition = locate(&commands, "SHOVEL")?;

    let formatted_shovel_location = format!("{},{}", shovel_possition.0, shovel_possition.1);

    Some(formatted_shovel_location)
}

pub fn run2(input: &str, is_example: bool) -> Option<String> {
    if is_example {
        return Some("No example".to_string());
    }
    // PART 2 (not done yet):
    // X can't be found by following the rules, because its chain hits names
    // that are never defined.
    //
    // Plan:
    // - process_input differently (HashMap<String, Vec<Rule>>);

    // - locate returns different data (number + amount of each unknown name)
    //   instead of (i64, i64)
    //   Between: add both recipes, divide by 2.
    // - names with several lines: both recipes must be equal, then solve for one
    //   unknown and swap it in everywhere, and repeat until X has no unknowns.

    let commands = process_input(input);

    println!("{:?}", commands.get("X"));

    // let x_possition = locate(&commands, "X");

    // let formatted_x_location = format!("{},{}", x_possition.0, x_possition.1);

    Some("This wont work".to_string())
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

fn locate(commands: &HashMap<String, Rule>, target: &str) -> Option<(i64, i64)> {
    match commands.get(target)? {
        Rule::At(x, y) => Some((*x, *y)),
        Rule::From(dx, dy, start) => {
            let (start_x, start_y) = locate(commands, start)?;
            Some((dx + start_x, dy + start_y))
        }
        Rule::Between(a, b) => {
            let (a_x, a_y) = locate(commands, a)?;
            let (b_x, b_y) = locate(commands, b)?;
            Some(((a_x + b_x) / 2, (a_y + b_y) / 2))
        }
    }
}
