use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("inputs/day04/real_input.txt").expect("File not found!");

    let reader = BufReader::new(file);

    let lines: Vec<String> = reader
        .lines()
        .map(|line| line.unwrap())
        .collect();

    let mut result_one = 0;

    for line in &lines {

        let bytes = line.as_bytes();

        for step in 1..=bytes.len() {
            if valid_period(bytes, step) {
                result_one += step;
                break;
            }
        }
    }

    let mut result_two = 0;

    let text: String = lines.join("");

        let bytes = text.as_bytes();

        for step in 1..=bytes.len() {
            if valid_period(bytes, step) {
                result_two += step;
                break;
            }
        }

    println!("Day_04_Answer_1: {}", result_one);
    println!("Day_04_Answer_2: {}", result_two);
}

fn valid_period(bytes: &[u8], step: usize) -> bool {
    let mut pattern = vec![b'?'; step];

    for (i, &c) in bytes.iter().enumerate() {
        if c == b'?' {
            continue;
        }

        let index = i % step;

        if pattern[index] == b'?' {
            pattern[index] = c;
        } else if pattern[index] != c {
            return false;
        }
    }

    true
}
