use std::collections::HashMap;

use aoc_2026::run_solution;

fn main() {
    run_solution(1, 1, part_1);
    run_solution(1, 2, part_2);
}

fn part_1(data: String) -> u64 {
    let numbers = parse_data(data);
    most_common_3_product(numbers)
}

fn part_2(data: String) -> u64 {
    let numbers = parse_data(data);
    least_common_3_product(numbers)
}

fn parse_data(data: String) -> Vec<u64> {
    data.lines().map(|l| l.parse().unwrap()).collect()
}

fn most_common_3_product(numbers: Vec<u64>) -> u64 {
    let counts = get_counts(&numbers);
    // Convert to a vector and sort in-place by the counts descending
    let mut counts_vec: Vec<(u64, u64)> = counts.into_iter().collect();
    counts_vec.sort_by(|(_, v1), (_, v2)| v2.cmp(v1));

    // Safe when there are fewer than 3 numbers
    // Take first 3 values and muliply together
    counts_vec.into_iter().take(3).fold(1, |a, (k, _)| a * k)
}

fn least_common_3_product(numbers: Vec<u64>) -> u64 {
    let counts = get_counts(&numbers);
    // Convert to a vector and sort in-place by the counts ascending
    let mut counts_vec: Vec<(u64, u64)> = counts.into_iter().collect();
    counts_vec.sort_by_key(|(_, v)| *v);
    counts_vec.into_iter().take(3).fold(1, |a, (k, _)| a * k)
}

fn get_counts(numbers: &[u64]) -> HashMap<u64, u64> {
    let mut counts: HashMap<u64, u64> = HashMap::new();
    // Count all the occurences of each number
    for number in numbers {
        counts.entry(*number).and_modify(|c| *c += 1).or_insert(1);
    }
    counts
}
