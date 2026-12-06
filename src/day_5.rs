use std::collections::HashSet;

use aoc_2026::run_solution;

fn main() {
    run_solution(5, 1, part_1);
    run_solution(5, 2, part_2);
}

fn part_1(data: String) -> u32 {
    let commands = parse_data(data);
    println!("{:?}", commands);

    let screen = Screen::new();
    let numbers = HashSet::from([0]);

    possible_numbers(&commands, screen, numbers, 0, Some(3))
        .into_iter()
        .sum()
}

fn part_2(data: String) -> u32 {
    let commands = parse_data(data);

    let screen = Screen::new();
    let numbers = HashSet::from([0]);

    possible_numbers(&commands, screen, numbers, 0, None)
        .into_iter()
        .sum()
}

fn parse_data(data: String) -> Vec<Command> {
    data.trim().split(" ").map(Command::from).collect()
}

fn possible_numbers(
    commands: &[Command],
    screen: Screen,
    mut numbers: HashSet<u32>,
    mut depth: u32,
    max_depth: Option<u32>,
) -> HashSet<u32> {
    if let Some(max_depth) = max_depth
        && max_depth == depth
    {
        return numbers;
    }
    depth += 1;
    for command in commands {
        let mut screen_cpy = screen.clone();
        if !screen_cpy.apply(command) {
            continue;
        }
        // Don't reject previously seen numbers when there is a limit, as it's possible to never
        // explore past them if the first branch to hit it was at its limit
        if !numbers.insert(screen_cpy.current_value()) && max_depth.is_none() {
            continue;
        }
        numbers = possible_numbers(commands, screen_cpy, numbers, depth, max_depth);
    }
    numbers
}

#[derive(Clone)]
struct Screen {
    value: String,
}

impl Screen {
    fn new() -> Self {
        Self {
            value: "0".to_string(),
        }
    }

    fn current_value(&self) -> u32 {
        self.value.parse().unwrap()
    }

    fn apply(&mut self, command: &Command) -> bool {
        let next_value = self._apply(command);
        // Return false if command didn't apply
        if next_value.len() > 4 || next_value == self.value {
            false
        } else {
            self.value = next_value;
            true
        }
    }

    fn _apply(&mut self, command: &Command) -> String {
        match command {
            Command::Append(digit) => self.value.clone() + digit,
            Command::Multiply(num) => (num * self.current_value()).to_string(),
            Command::Divide(num) => (self.current_value() / num).to_string(),
            Command::Replace(from, to) => self.value.replace(from, to),
            Command::Oct => {
                let mut num = self.current_value();
                let mut chars: Vec<char> = vec![];
                // Keep dividing by base, each remainder fills the next highest order digit
                loop {
                    let remainder = num % 8;
                    chars.push(remainder.to_string().chars().nth(0).unwrap());
                    num /= 8;

                    if num == 0 {
                        break;
                    }
                }
                // Reverse as the earliest (and lowest order) digits are appended first
                chars.into_iter().rev().collect()
            }
            Command::Bksp => {
                let (mut value, _) = self.value.split_at(self.value.len() - 1);
                if value.is_empty() {
                    value = "0";
                }
                value.to_string()
            }
        }
    }
}

#[derive(Debug)]
enum Command {
    Append(String),
    Multiply(u32),
    Divide(u32),
    Replace(String, String),
    Oct,
    Bksp,
}

impl From<&str> for Command {
    fn from(value: &str) -> Self {
        match value {
            "[oct]" => Self::Oct,
            "[bksp]" => Self::Bksp,
            other => {
                let chars: Vec<char> = other.chars().collect();

                if chars.len() == 3 {
                    // [A] case
                    Self::Append(chars[1].to_string())
                } else if other.len() == 6 {
                    // [A->B] case
                    Self::Replace(chars[1].to_string(), chars[4].to_string())
                } else if chars.len() == 4 {
                    // [*A] or [/A] case
                    let num = chars[2].to_digit(10).unwrap();

                    if chars[1] == '*' {
                        Self::Multiply(num)
                    } else if chars[1] == '/' {
                        Self::Divide(num)
                    } else {
                        panic!("Invalid command: {}", other);
                    }
                } else {
                    panic!("Invalid command: {}", other);
                }
            }
        }
    }
}
