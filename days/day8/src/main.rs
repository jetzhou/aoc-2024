use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufRead, BufReader, Result};
use std::time::Instant;

const INPUT: &str = "./days/day8/input.txt";

fn main() {
    let start: Instant = Instant::now();

    let antenna = match read_input(INPUT) {
        Ok(r) => r,
        Err(e) => {
            panic!("{:?}", e);
        }
    };
    let result = part1_and_2(&antenna);
    println!("result: {result}");
    println!("Time: {:?}", start.elapsed());
}

fn part1_and_2(antenna: &Vec<Vec<char>>) -> usize {
    let mut frequencies = HashMap::<char, Vec<(usize, usize)>>::new();
    for i in 0..antenna.len() {
        for j in 0..antenna[0].len() {
            let freq = antenna[i][j];
            if freq == '.' {
                continue;
            }
            frequencies
                .entry(freq)
                .or_insert(Vec::<(usize, usize)>::new())
                .push((i, j));
        }
    }

    let mut antinodes = HashSet::<(usize, usize)>::new();
    for (freq, locations) in frequencies {
        antinodes.extend(find_antinodes(&antenna, &locations))
    }

    // let mut sorted = antinodes.iter().collect::<Vec<_>>();
    // sorted.sort();
    // dbg!(sorted);
    antinodes.len()
}

fn find_antinodes(
    antenna: &Vec<Vec<char>>,
    locations: &Vec<(usize, usize)>,
) -> HashSet<(usize, usize)> {
    let mut antinodes = HashSet::<(usize, usize)>::new();
    let height = antenna.len();
    let width = antenna[0].len();

    for (i, location_1) in locations[..locations.len() - 1].iter().enumerate() {
        for location_2 in locations[i + 1..].iter() {
            let mut factor = 0;
            loop {
                let i_coord = ((factor + 1) * location_1.0).checked_sub(factor * location_2.0);
                let j_coord = ((factor + 1) * location_1.1).checked_sub(factor * location_2.1);
                let candidate = match i_coord.zip(j_coord) {
                    Some(c) => c,
                    None => break,
                };

                if !in_bound(candidate, height, width) {
                    break;
                }

                antinodes.insert(candidate);
                factor += 1;
            }

            let mut factor = 0;
            loop {
                let i_coord = ((factor + 1) * location_2.0).checked_sub(factor * location_1.0);
                let j_coord = ((factor + 1) * location_2.1).checked_sub(factor * location_1.1);
                let candidate = match i_coord.zip(j_coord) {
                    Some(c) => c,
                    None => break,
                };

                if !in_bound(candidate, height, width) {
                    break;
                }
                antinodes.insert(candidate);
                factor += 1;
            }
        }
    }
    antinodes
}

fn in_bound(loc: (usize, usize), height: usize, width: usize) -> bool {
    loc.0 < height && loc.1 < width
}

fn read_input(path: &str) -> Result<Vec<Vec<char>>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    reader
        .lines()
        .map(|line| line.map(|l| l.chars().collect()))
        .collect()
}
