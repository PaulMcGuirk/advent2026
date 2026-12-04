use std::time::Instant;
use std::{env, fs};

const DEFAULT_FILEPATH: &str = "./input/input.txt";

fn read_and_parse_input(filepath: &str) -> Vec<Vec<char>> {
    fs::read_to_string(filepath)
        .unwrap_or_else(|e| panic!("Could not read file {filepath}: {e}"))
        .trim()
        .lines()
        .map(|line| line.trim().chars().collect::<Vec<_>>())
        .collect()
}

fn solve(barcodes: &Vec<Vec<char>>) -> (usize, usize) {
    let part_one = barcodes.iter().map(|bc| minimum_inst(bc)).sum();
    let combined_bar_code = barcodes.iter().flat_map(|c| c.clone()).collect::<Vec<_>>();
    let part_two = minimum_inst(&combined_bar_code);

    (part_one, part_two)
}

fn minimum_inst(barcode: &Vec<char>) -> usize {
    (1..=barcode.len())
        .find(|&l| find_inst(l, barcode))
        .unwrap_or_else(|| panic!("No solution found for {:?}", barcode))
}

fn find_inst(length: usize, barcode: &Vec<char>) -> bool {
    let mut insts: Vec<Vec<char>> = vec![vec![]];

    'inst_loop: while let Some(inst) = insts.pop() {
        for i in 0..inst.len() {
            for j in (i..barcode.len()).step_by(length) {
                if (barcode[j] != '?') && (barcode[j] != inst[i]) {
                    continue 'inst_loop;
                }
            }
        }

        if inst.len() == length {
            return true;
        }

        for char in ['r', 'o', 'y', 'g', 'b', 'v'] {
            let mut new_inst = inst.clone();
            new_inst.push(char);
            insts.push(new_inst)
        }
    }

    false
}

fn main() {
    println!("Advent of Code 2026");
    println!("Day 3: Perilous Pier");

    let now = Instant::now();

    let args = env::args().collect::<Vec<_>>();
    let filepath = if args.len() > 1 {
        &args[1]
    } else {
        DEFAULT_FILEPATH
    };

    let barcodes = read_and_parse_input(filepath);

    let (part_one, part_two) = solve(&barcodes);
    println!("Part one: {}", part_one);
    println!("Part two: {}", part_two);

    println!("Elasped time: {}ms", now.elapsed().as_millis());
}
