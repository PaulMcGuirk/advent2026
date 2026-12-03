use std::collections::HashMap;
use std::time::Instant;
use std::{env, fs};

const DEFAULT_FILEPATH: &str = "./input/input.txt";
const PATTERN: &str = "roygbv";

fn read_and_parse_input(filepath: &str) -> Vec<char> {
    fs::read_to_string(filepath)
        .unwrap_or_else(|e| panic!("Could not read file {filepath}: {e}"))
        .trim()
        .chars()
        .collect()
}

fn solve_part_one(program: &[char]) -> u64 {
    let pattern_length = PATTERN.len() as i32;
    let slots = PATTERN
        .chars()
        .enumerate()
        .map(|(pos, ch)| (ch, pos as i32))
        .collect::<HashMap<_, _>>();

    let mut loc = 0i32;
    let mut dist = 0u64;

    for step in program.iter() {
        let next = slots[step];

        let delta = next - loc;
        let delta = if delta <= 0 {
            delta + pattern_length
        } else {
            delta
        } as u64;

        dist += delta;
        loc = next;
    }

    dist
}

fn solve_part_two(program: &[char]) -> u64 {
    let mut counts: HashMap<char, u64> = PATTERN.chars().map(|ch| (ch, 0)).collect();

    for ch in program {
        *counts.entry(*ch).or_insert(0) += 1;
    }

    let mut loc = 6;
    let mut res = 6 * counts[&'r'];

    let pattern_chars = PATTERN.chars().collect::<Vec<_>>();

    for next in (1..6).rev() {
        let next_ch = pattern_chars[next];
        if counts[&next_ch] == 0 {
            continue;
        }

        res += 6 - (loc as u64 - next as u64);
        res += 6 * (counts[&next_ch] - 1);

        loc = next;
    }

    res
}

fn main() {
    println!("Advent of Code 2026");
    println!("Day 2: Fulminating Farmland");

    let now = Instant::now();

    let args = env::args().collect::<Vec<_>>();
    let filepath = if args.len() > 1 {
        &args[1]
    } else {
        DEFAULT_FILEPATH
    };

    let program = read_and_parse_input(filepath);

    let part_one = solve_part_one(&program);
    let part_two = solve_part_two(&program);
    println!("Part one: {}", part_one);
    println!("Part two: {}", part_two);

    println!("Elasped time: {}ms", now.elapsed().as_millis());
}
