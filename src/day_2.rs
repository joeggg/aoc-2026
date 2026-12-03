use std::collections::HashMap;

use aoc_2026::run_solution;

fn main() {
    run_solution(2, 1, part_1);
    run_solution(2, 1, part_2);
}

fn part_1(data: String) -> u64 {
    let instructions = parse_data(data);
    find_total_distance(instructions)
}

fn part_2(data: String) -> u64 {
    let instructions = parse_data(data);
    find_maximum_possible_distance(instructions)
}

fn parse_data(data: String) -> Vec<char> {
    let valid_chars = "roygbv";
    data.chars().filter(|c| valid_chars.contains(*c)).collect()
}

fn to_num(instruction: char) -> u64 {
    match instruction {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid character: {}", instruction),
    }
}

fn find_total_distance(instructions: Vec<char>) -> u64 {
    let mut total = 0;
    let mut current_num = 0;
    for instruction in instructions {
        let next_num = to_num(instruction);
        if next_num > current_num {
            total += next_num - current_num
        } else {
            // Wrap around
            total += (6 - current_num) + next_num
        }
        current_num = next_num;
    }
    total
}

fn find_maximum_possible_distance(instructions: Vec<char>) -> u64 {
    let mut counts: HashMap<u64, u64> = HashMap::new();

    for instruction in instructions {
        counts
            .entry(to_num(instruction))
            .and_modify(|c| *c += 1)
            .or_insert(1);
    }

    // Total starts at 6 as we assume we have already travelled to the first instruction
    let mut total = 6;
    // Start current char at 'r' / 0
    let mut current = 0;
    while let Some(count) = counts.remove(&current) {
        // 6 distance between each waypoint of the same colour
        // don't include first one as was travelled to already
        total += 6 * (count - 1);
        // Find next num, first get distances to each from current
        let mut distances: HashMap<u64, u64> = HashMap::new();
        for next in counts.keys() {
            let distance = if *next > current {
                *next - current
            } else {
                // Wrap around
                (6 - current) + *next
            };
            distances.insert(*next, distance);
        }
        // Get maximum distance waypoint
        if let Some((num, dist)) = distances.into_iter().max_by_key(|(_, d)| *d) {
            current = num;
            total += dist;
        } else {
            break;
        }
    }

    total
}
