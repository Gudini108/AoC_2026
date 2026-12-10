use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("inputs/day05/real_input.txt").expect("File not found!");

    let reader = BufReader::new(file);

    let lines: Vec<String> = reader
        .lines()
        .map(|line| line.unwrap())
        .collect();

    let mut result_one = 0;
    let mut result_two = 0;

    for line in &lines {
        let cleaned = &line.replace(['[', ']'], "");

        let chunks: Vec<&str> = cleaned
            .split_whitespace()
            .collect();

        let mut nums: HashSet<i64> = HashSet::new();

        make_numbers(&chunks, 0, 0, &mut nums);

        result_one = nums.into_iter().sum::<i64>();

        let mut nums_inf: HashSet<i64> = HashSet::new();

        make_numbers_inf(&chunks, 0, &mut nums_inf);

        result_two = nums_inf.into_iter().sum::<i64>();
    }

    println!("Day_05_Answer_1: {}", result_one);
    println!("Day_05_Answer_2: {}", result_two);
}

fn make_numbers(rules: &[&str], curr_num: i64, depth: i8, nums: &mut HashSet<i64>) {
    for rule in rules {
        if depth == 3 {
            return;
        }

        let next_num = get_num(rule, curr_num);
        nums.insert(next_num);

        make_numbers(rules, next_num, depth + 1, nums);
    }
}

fn make_numbers_inf(rules: &[&str], curr_num: i64, nums: &mut HashSet<i64>) {
    for rule in rules {

        let next_num = get_num(rule, curr_num);

        if next_num >= 10_000 {
            continue;
        }

        if nums.insert(next_num) {
            make_numbers_inf(rules, next_num, nums);
        }
    }
}

fn get_num(rule: &str, num: i64) -> i64 {
    match rule.as_bytes() {
        [b'*', digit] => num * (digit - b'0') as i64,

        [b'/', digit] => num / (digit - b'0') as i64,

        [b'o', ..] => format!("{:o}", num).parse::<i64>().unwrap(),

        [b'b', ..] => num / 10,

        [from, b'-', b'>', to] => num
            .to_string()
            .replace(*from as char, &(*to as char).to_string())
            .parse::<i64>()
            .unwrap(),

        [digit] if digit.is_ascii_digit() => {
            num * 10 + (digit - b'0') as i64
        }

        _ => panic!("Unknown rule: {:?}", rule),
    }
}