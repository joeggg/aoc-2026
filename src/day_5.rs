use std::collections::HashSet;

use aoc_2026::run_solution;

fn main() {
    run_solution(5, 1, part_1);
}

fn part_1(data: String) -> u32 {
    let commands = parse_data(data);
    possible_numbers(commands).into_iter().sum()
}

fn possible_numbers(commands: Vec<Command>) -> HashSet<u32> {
    let mut numbers: HashSet<u32> = HashSet::from([0]);
    for command1 in commands.iter() {
        let mut screen = Screen::new();
        screen.apply(command1);
        numbers.insert(screen.current_value());
        for command2 in commands.iter() {
            let mut screen = Screen::new();
            screen.apply(command1);
            screen.apply(command2);
            numbers.insert(screen.current_value());
            for command3 in commands.iter() {
                let mut screen = Screen::new();
                screen.apply(command1);
                screen.apply(command2);
                screen.apply(command3);
                numbers.insert(screen.current_value());
            }
        }
    }
    numbers
}

fn parse_data(data: String) -> Vec<Command> {
    data.trim().split(" ").map(Command::from).collect()
}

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

    fn apply(&mut self, command: &Command) {
        match command {
            Command::Append(digit) => self.value += digit,
            Command::Multiply(num) => self.value = (num * self.current_value()).to_string(),
            Command::Divide(num) => self.value = (self.current_value() / num).to_string(),
            Command::Replace(from, to) => self.value = self.value.replace(from, to),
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
                self.value = chars.into_iter().rev().collect()
            }
            Command::Bksp => {
                let _ = self.value.split_off(self.value.len() - 1);
                if self.value.is_empty() {
                    self.value = "0".to_string();
                }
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
