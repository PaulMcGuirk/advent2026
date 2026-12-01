use std::collections::HashMap;
use std::time::Instant;
use std::{env, fs};

const DEFAULT_FILEPATH: &str = "./input/input.txt";

fn read_and_parse_input(filepath: &str) -> Vec<u64> {
    let input = fs::read_to_string(filepath).expect(&format!("Could not read file {}", filepath));

    input
        .trim()
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .collect()
}

fn solve(crates: &Vec<u64>) -> (u64, u64) {
    let mut counts = HashMap::<u64, u32>::new();

    for &id in crates.iter() {
        *counts.entry(id).or_insert(0) += 1;
    }

    let counts = {
        let mut counts = counts.iter().collect::<Vec<_>>();
        counts.sort_by_key(|(_, count)| *count);
        counts
    };

    let part_one = counts
        .iter()
        .skip(counts.len() - 3)
        .take(3)
        .fold(1u64, |prod, (id, _)| prod * **id);

    let part_two = counts
        .iter()
        .take(3)
        .fold(1u64, |prod, (id, _)| prod * **id);

    (part_one, part_two)
}

fn main() {
    println!("Advent of Code 2026");
    println!("Day 1: Dusty Shed");

    let now = Instant::now();

    let args = env::args().collect::<Vec<_>>();
    let filepath = if args.len() > 1 {
        &args[1]
    } else {
        DEFAULT_FILEPATH
    };

    let crates = read_and_parse_input(&filepath);

    let (part_one, part_two) = solve(&crates);
    println!("Part one: {}", part_one);
    println!("Part two: {}", part_two);

    println!("Elasped time: {}ms", now.elapsed().as_millis());
}
