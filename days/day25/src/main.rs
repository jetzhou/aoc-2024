use itertools::Itertools;
use std::collections::{HashMap, VecDeque};
use std::time::Instant;

const INPUT: &str = include_str!("../example.txt");

fn main() {
    let start: Instant = Instant::now();
    println!("Part 1 result: {:?}", part_1());
    println!("Time: {:?}", start.elapsed());

    let start: Instant = Instant::now();
    println!("Part 2 result: {:?}", part_2());
    println!("Time: {:?}", start.elapsed());
}

fn part_1() -> usize {
    let mut locks = Vec::<[u8; 5]>::new();
    let mut keys = Vec::<[u8; 5]>::new();

    INPUT.split("\n\n").for_each(|block| {
        let to_count = block.lines().skip(1).take(5).collect::<Vec<_>>();
        let mut shape = [0_u8; 5];
        for line in to_count {
            let chars = line.chars().enumerate().for_each(|(i, char)| {
                shape[i] += if char == '#' { 1_u8 } else { 0_u8 };
            });
        }
        if block.starts_with('#') {
            locks.push(shape);
        } else {
            keys.push(shape);
        }
    });

    locks
        .iter()
        .cartesian_product(keys.iter())
        .filter(|(&lock, &key)| (0..5).all(|i| lock[i] + key[i] <= 5))
        .count()
}

fn part_2() -> usize {
    0
}
