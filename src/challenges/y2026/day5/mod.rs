// cargo run -- 2026 5 example
// example output is 16

pub fn run1(input: &str) -> Option<String> {
    // 1. Iterate over the instructions in brackets
    // 2. get any result of the equation from 0 and save them when the result is uniquer checking the symbol I can use .contains()
    // 3. make every possible sequence of 2 and save the unique results (including repeating own)
    // 4. make every possible sequence of 3 and save the unique results (including repeating own)
    // 5. return the sum of all unique results

    // let mut calculations_results: Vec<u32> = Vec::new();

    // let extracted_input = extract_bracketed(input);

    None
}

pub fn run2(input: &str) -> Option<String> {
    None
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
