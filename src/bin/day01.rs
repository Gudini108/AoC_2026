use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {

    let file = File::open("inputs/day01/real_input.txt").expect("File not found!");

    let reader = BufReader::new(file);

    let mut dict: HashMap<String, i32> = HashMap::new();

    for line in reader.lines() {
        let line = line.expect("Failed to read line");

        *(&mut dict).entry(line).or_insert(0)+=1;
    }

    let mut pairs: Vec<_> = dict.iter().collect();

    pairs.sort_by(|a, b| b.1.cmp(a.1));

    let result_one: i64 = pairs
        .iter()
        .take(3)
        .map(|(key, _)| key.parse::<i64>().expect("Invalid integer"))
        .product();

    let result_two: i64 = pairs
        .iter()
        .rev()
        .take(3)
        .map(|(key, _)| key.parse::<i64>().expect("Invalid integer"))
        .product();

    println!("Day_01_Answer_1: {}", result_one);
    println!("Day_01_Answer_2: {}", result_two);
}