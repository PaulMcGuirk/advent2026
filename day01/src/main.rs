use std::collections::HashMap;
use std::time::Instant;
use std::{env, fs};

const DEFAULT_FILEPATH: &str = "./input/input.txt";

fn read_and_parse_input(filepath: &str) -> Vec<u64> {
    let input = fs::read_to_string(filepath)
        .unwrap_or_else(|e| panic!("Could not read file {filepath}: {e}"));

    input
        .trim()
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .collect()
}

fn solve(crates: &[u64]) -> (u64, u64) {
    let mut counts = HashMap::<u64, u32>::new();

    for &id in crates.iter() {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut by_count: Vec<(u64, u32)> = counts.into_iter().collect();
    by_count.sort_unstable_by_key(|&(_, count)| count);

    let ids = by_count.iter().map(|&(id, _)| id);

    let part_one = ids.clone().rev().take(3).product();
    let part_two = ids.take(3).product();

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

    let crates = read_and_parse_input(filepath);

    let (part_one, part_two) = solve(&crates);
    println!("Part one: {}", part_one);
    println!("Part two: {}", part_two);

    println!("Elasped time: {}ms", now.elapsed().as_millis());
}
