use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("inputs/day02/real_input.txt").expect("File not found!");

    let reader = BufReader::new(file);

    let mut result_one = 0;
    let mut result_two = 0;

    for line in reader.lines() {
        let line = line.expect("Failed to read line");

        let move_pattern = "roygbv";

        let chars: Vec<char> = line.chars().collect();
        let move_chars: Vec<char> = move_pattern.chars().collect();

        let mut start_char = move_chars[0];

        let mut char_set = HashSet::new();

        for char in chars {
            if false == char_set.contains(&char) {
                char_set.insert(char);
            } else {
                result_two += move_pattern.len() as i64;
            }

            result_one += distance(move_pattern, start_char, char);
            start_char = char;
        }

        start_char = move_chars[0];
        for char in move_chars.into_iter().rev() {
            if char == 'r' {
                result_two += move_pattern.len() as i64;
                break;
            }
            if true == char_set.contains(&char) {
                let dist_1 = distance(move_pattern, start_char, char);
                let dist_2 = distance(move_pattern, char, start_char);
                result_two += dist_1.max(dist_2);
                start_char = char;
            }
        }
    }


    println!("Day_02_Answer_1: {}", result_one);
    println!("Day_02_Answer_2: {}", result_two);
}

fn distance(pattern: &str, from: char, to: char) -> i64 {
    if from == to {
        return pattern.len() as i64;
    }

    let len = pattern.chars().count();

    let Some(from) = pattern.chars().position(|c| c == from) else {
        return 0;
    };

    let Some(to) = pattern.chars().position(|c| c == to) else {
        return 0;
    };

    ((to + len - from) % len) as i64
}
