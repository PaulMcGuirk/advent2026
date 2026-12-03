use std::time::Instant;
use std::{env, fs};

const DEFAULT_FILEPATH: &str = "./input/input.txt";

fn read_and_parse_input(filepath: &str) -> Vec<Vec<bool>> {
    fs::read_to_string(filepath)
        .unwrap_or_else(|e| panic!("Could not read file {filepath}: {e}"))
        .trim()
        .lines()
        .map(|line| line.trim().chars().map(|c| c == '#').collect::<Vec<_>>())
        .collect()
}

fn solve(grid: &Vec<Vec<bool>>) -> (u32, u32) {
    let grid_size = grid.len();
    assert_eq!(grid_size, grid[0].len(), "Grid is not square");

    let mut part_one = 0;
    let mut part_two = 0;
    for i in 0..(grid_size - 1) {
        for j in 0..(grid_size - 1) {
            // corner 1 (top-left)
            if !grid[i][j] {
                continue;
            }

            for d_i in 0.. {
                if i + d_i >= grid_size {
                    break;
                }
                for d_j in 1.. {
                    if j + d_j >= grid_size {
                        break;
                    }

                    // corner 2 (top-right)
                    let next_i = i + d_i;
                    let next_j = j + d_j;
                    if !grid[next_i][next_j] {
                        continue;
                    }

                    // corner 3 (bottom-right)
                    let next_i = next_i + d_j;
                    if next_i >= grid_size {
                        continue;
                    }

                    let next_j = next_j as i32 - d_i as i32;
                    if next_j < 0 {
                        continue;
                    }
                    let next_j = next_j as usize;
                    if next_j >= grid_size {
                        continue;
                    }

                    if !grid[next_i][next_j] {
                        continue;
                    }

                    // corner 4 (bottom-left)
                    let next_i = next_i as i32 - d_i as i32;
                    if next_i < 0 {
                        continue;
                    }
                    let next_i = next_i as usize;
                    if next_i >= grid_size {
                        continue;
                    }

                    let next_j = next_j as i32 - d_j as i32;
                    if next_j < 0 {
                        continue;
                    }
                    let next_j = next_j as usize;
                    if next_j >= grid_size {
                        continue;
                    }

                    if !grid[next_i][next_j] {
                        continue;
                    }

                    part_two += 1;

                    if d_i == 0 {
                        part_one += 1;
                    }
                }
            }
        }
    }

    (part_one, part_two)
}

fn main() {
    println!("Advent of Code 2026");
    println!("Day 3: Foggy Forest");

    let now = Instant::now();

    let args = env::args().collect::<Vec<_>>();
    let filepath = if args.len() > 1 {
        &args[1]
    } else {
        DEFAULT_FILEPATH
    };

    let grid = read_and_parse_input(filepath);

    let (part_one, part_two) = solve(&grid);
    println!("Part one: {}", part_one);
    println!("Part two: {}", part_two);

    println!("Elasped time: {}ms", now.elapsed().as_millis());
}
