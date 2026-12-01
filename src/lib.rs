use core::fmt;
use std::{env, fs, time::Instant};

pub fn run_solution<F, T>(day: u8, part: u8, func: F) -> T
where
    F: FnOnce(String) -> T,
    T: fmt::Debug,
{
    let data = load_data(day);

    let start = Instant::now();
    let result = func(data);
    let end = start.elapsed();

    print!("Day {} Part {}: {:?} ", day, part, result);
    println!("(took {:.3}ms)", end.as_secs_f64() * 1000.0);
    result
}

fn load_data(day: u8) -> String {
    // Get target data from first arg with a default
    let target = env::args().nth(2).unwrap_or("input".to_string());
    let path = format!("data/day-{}/{}.txt", day, target);
    fs::read_to_string(&path).unwrap_or_else(|_| panic!("Data does not exist at path: {}", path))
}
