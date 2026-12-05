use aoc_2026::run_solution;

fn main() {
    run_solution(4, 1, part_1);
    run_solution(4, 2, part_2);
}

fn part_1(data: String) -> u64 {
    let barcodes = parse_data(data);
    find_minimum_instructions(barcodes)
}

fn part_2(data: String) -> u64 {
    let barcode = parse_data_one_barcode(data);
    find_minimum_instructions(vec![barcode])
}

fn parse_data(data: String) -> Vec<String> {
    data.lines().map(String::from).collect()
}

fn parse_data_one_barcode(data: String) -> String {
    data.replace("\n", "")
}

fn find_minimum_instructions(barcodes: Vec<String>) -> u64 {
    let mut total = 0;
    for barcode in barcodes {
        if barcode.is_empty() {
            continue;
        }
        // Initialise instructions to a single ?
        let mut instructions: Vec<char> = vec!['?'];

        loop {
            let done = barcode.chars().enumerate().all(|(i, colour)| {
                // Don't check any ? as they can be any colour
                if colour == '?' {
                    return true;
                }
                // Find what instruction would be at this point in the barcode given what we have so
                // far for the instructions
                let instruction_idx = i % instructions.len();
                let expected_instruction = instructions[instruction_idx];
                if expected_instruction == colour {
                    return true;
                }
                // Modify ? instructions to the specific colour, so it's taken into account later
                if expected_instruction == '?' {
                    instructions[instruction_idx] = colour;
                    return true;
                }
                // Doesn't match, must append a ? and restart the whole process
                // Create a new set of unspecified instructions, in case we can realign
                // e.g. ?rv would first produce 'r', but on hitting 'v' we don't want to enforce that
                // the expanded instructions must be "r?"
                instructions = vec!['?'; instructions.len() + 1];
                false
            });
            if done {
                break;
            }
        }

        total += instructions.len() as u64
    }
    total
}
