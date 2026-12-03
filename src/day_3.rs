use aoc_2026::run_solution;

fn main() {
    run_solution(3, 1, part_1);
}

fn part_1(data: String) -> u64 {
    let map = parse_data(data);
    find_squares_count(map)
}

fn parse_data(data: String) -> Vec<Vec<char>> {
    data.lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().collect())
        .collect()
}

fn find_squares_count(map: Vec<Vec<char>>) -> u64 {
    let mut total = 0;
    let height = map.len() as i64;

    for (i, row) in map.iter().enumerate() {
        // find every unique pair of 2 trees on a line
        for (j1, pos) in row.iter().enumerate() {
            if *pos != '#' {
                continue;
            }
            for (j2, other_pos) in row.iter().enumerate().skip(j1 + 1) {
                if *other_pos != '#' {
                    continue;
                }
                // pair found
                let dist = j2 as i64 - j1 as i64;
                let below_i = (i as i64) + dist;
                // check for corresponding trees on lines below as far away as the distance between
                if below_i < height {
                    let ii = below_i as usize;
                    if map[ii][j1] == '#' && map[ii][j2] == '#' {
                        total += 1;
                    }
                }
            }
        }
    }
    total
}
