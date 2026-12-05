use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("inputs/day03/real_input.txt").expect("File not found!");

    let reader = BufReader::new(file);

    let matrix: Vec<Vec<char>> = reader
        .lines()
        .map(|l| l.unwrap().chars().collect())
        .collect();

    let mut result_one = 0;
    let mut result_two = 0;

    let mut coords: Vec<(usize, usize)> = Vec::new();

    for (row, cells) in matrix.iter().enumerate() {
        for (col, &cell) in cells.iter().enumerate() {
            if cell == '#' {
                coords.push((row, col));
            }
        }
    }

    let points: HashSet<(i64, i64)> = coords
        .iter()
        .map(|&(r, c)| (r as i64, c as i64))
        .collect();

    for i in 0..coords.len() {
        let mut distance_dict: HashMap<usize, usize> = HashMap::new();

        for j in (i + 1)..coords.len() {
            if let Some(coord_distance) = distance(coords[i], coords[j]) {
                *distance_dict.entry(coord_distance).or_insert(0) += 1;
                if distance_dict.get(&coord_distance) == Some(&3) {
                    result_one += 1;
                }
            }

            let a = (coords[i].0 as i64, coords[i].1 as i64);
            let b = (coords[j].0 as i64, coords[j].1 as i64);

            let (c, d) = rotate(a, b);

            if a < c && a < d
                && points.contains(&c)
                && points.contains(&d)
            {
                result_two += 1;
            }
        }
    }

    println!("Day_03_Answer_1: {}", result_one);
    println!("Day_03_Answer_2: {}", result_two);
}

fn distance(from: (usize, usize), to: (usize, usize)) -> Option<usize> {
    if to.0 < from.0 || to.1 < from.1 || from == to {
        return None;
    }

    let dx = to.0 - from.0;
    let dy = to.1 - from.1;

    if dx == 0 || dy == 0 || dx == dy {
        Some(dx.max(dy))
    } else {
        None
    }
}

fn rotate(a: (i64, i64), b: (i64, i64)) -> ((i64, i64), (i64, i64)) {
    let dr = b.0 - a.0;
    let dc = b.1 - a.1;

    let c = (a.0 - dc, a.1 + dr);
    let d = (b.0 - dc, b.1 + dr);

    (c, d)
}
