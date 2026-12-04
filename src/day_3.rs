use aoc_2026::run_solution;

fn main() {
    run_solution(3, 1, part_1);
    run_solution(3, 1, part_2);
}

fn part_1(data: String) -> u64 {
    let map = parse_data(data);
    find_squares_count(map)
}

fn part_2(data: String) -> u64 {
    let map = parse_data(data);
    find_squares_count_2(map)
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

fn find_squares_count_2(map: Vec<Vec<char>>) -> u64 {
    let mut total = 0;
    let height = map.len() as i64;
    for (i1, row) in map.iter().enumerate() {
        for (j1, pos) in row.iter().enumerate() {
            if *pos != '#' {
                continue;
            }
            // Check every line from the current one and below, at j > current
            for (i2, row) in map.iter().enumerate().skip(i1) {
                for (j2, other_pos) in row.iter().enumerate().skip(j1 + 1) {
                    if *other_pos != '#' {
                        continue;
                    }
                    // pair found where corner 1 will always be above/left of corner 2 (or directly horizonal)
                    // instead of recording a single distance, we require both i and j distances, then move i the j
                    // distance, and j the i distance from each of the 2 found corners
                    let i_dist = i2 as i64 - i1 as i64;
                    let j_dist = j2 as i64 - j1 as i64;

                    // other 2 corners below/left of the first 2
                    let i3 = (i1 as i64) + j_dist;
                    let j3 = (j1 as i64) - i_dist;
                    let i4 = (i2 as i64) + j_dist;
                    let j4 = (j2 as i64) - i_dist;

                    // Corner 4 is always below 2, so will go out of bounds in i first
                    // Corner 3 is always left of 1, so will go out of bounds in j first
                    if i4 < height
                        && j3 >= 0
                        && map[i3 as usize][j3 as usize] == '#'
                        && map[i4 as usize][j4 as usize] == '#'
                    {
                        total += 1;
                    }
                }
            }
        }
    }
    total
}
