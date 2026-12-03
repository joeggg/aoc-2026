use aoc_2026::run_solution;

fn main() {
    run_solution(2, 1, part_1);
}

fn part_1(data: String) -> u64 {
    let instructions = parse_data(data);
    find_total_distance(instructions)
}

fn parse_data(data: String) -> Vec<char> {
    let valid_chars = "roygbv";
    data.chars().filter(|c| valid_chars.contains(*c)).collect()
}

fn find_total_distance(instructions: Vec<char>) -> u64 {
    let mut total = 0;
    let mut current_num = 0;
    for instruction in instructions {
        let next_num = match instruction {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Invalid character: {}", instruction),
        };
        if next_num > current_num {
            total += next_num - current_num
        } else {
            total += (6 - current_num) + next_num
        }
        current_num = next_num;
    }
    total
}
