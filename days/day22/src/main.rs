use std::collections::{HashMap, HashSet};
use std::time::Instant;

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let start = Instant::now();
    println!("Result for part 1: {:?}", part_1());
    println!("Elapsed time: {:?}", start.elapsed());

    let start = Instant::now();
    println!("Result for part 2: {:?}", part_2());
    println!("Elapsed time: {:?}", start.elapsed());
}

fn part_1() -> usize {
    INPUT
        .lines()
        .flat_map(|l| l.parse::<usize>())
        .flat_map(|secret| (Price { secret }).into_iter().take(2000).last())
        .sum()
}

fn part_2() -> usize {
    let mut sums = HashMap::<Seq, usize>::new();
    INPUT
        .lines()
        .flat_map(|l| l.parse::<usize>())
        .map(|secret| {
            (Price { secret })
                .into_iter()
                .take(2000)
                .collect::<Vec<_>>()
        })
        .for_each(|prices| {
            let mut seen = HashSet::<Seq>::new();
            for group in prices.windows(5) {
                let remainders = group.iter().map(|n| (n % 10) as i8).collect::<Vec<_>>();
                let seq = (
                    remainders[1] - remainders[0],
                    remainders[2] - remainders[1],
                    remainders[3] - remainders[2],
                    remainders[4] - remainders[3],
                );
                if !seen.contains(&seq) {
                    *sums.entry(seq).or_insert(0) += remainders[4] as usize;
                    seen.insert(seq);
                }
            }
        });
    match sums.values().max() {
        Some(&m) => m,
        None => panic!("No max found"),
    }
}

type Seq = (i8, i8, i8, i8);

struct Price {
    secret: usize,
}

impl Iterator for Price {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        self.secret = ((self.secret * 64) ^ self.secret) % 16777216;
        self.secret = ((self.secret / 32) ^ self.secret) % 16777216;
        self.secret = ((self.secret * 2048) ^ self.secret) % 16777216;
        Some(self.secret)
    }
}
