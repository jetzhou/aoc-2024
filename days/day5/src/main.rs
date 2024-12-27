use std::cmp::Ordering;
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader, Result};
use std::time::Instant;

const RULES_INPUT: &str = "./days/day5/rules.txt";
const UPDATES_INPUT: &str = "./days/day5/updates.txt";

fn main() {
    let start: Instant = Instant::now();
    let result = part2();
    println!("result: {:?}", result);
    println!("Time: {:?}", start.elapsed());
}

#[allow(dead_code)]
fn part1() -> Result<usize> {
    let rules = read_rules()?;
    let updates = read_updates()?;

    let mut sum: usize = 0;
    for update in updates {
        if check_update(&update, &rules) {
            let midpoint = update[update.len() / 2];
            sum += midpoint;
        }
    }
    Ok(sum)
}

fn part2() -> Result<usize> {
    let rules = read_rules()?;
    let updates = read_updates()?;

    let mut sum: usize = 0;
    for mut update in updates {
        if check_update(&update, &rules) {
            continue;
        }
        update.sort_by(|a, b| {
            if rules.contains(&(*a, *b)) {
                return Ordering::Less;
            } else if rules.contains(&(*b, *a)) {
                return Ordering::Greater;
            } else {
                return Ordering::Equal;
            }
        });
        sum += update[update.len() / 2];
    }
    Ok(sum)
}

fn check_update(update: &Vec<usize>, rules: &HashSet<(usize, usize)>) -> bool {
    for i in 0..update.len() - 1 {
        for j in i + 1..update.len() {
            let reverse_ordering = (update[j], update[i]);
            // println!("testing {:?} at i: {i}, j: {j}", reverse_ordering);
            if rules.contains(&reverse_ordering) {
                return false;
            }
        }
    }
    true
}

fn read_rules() -> Result<HashSet<(usize, usize)>> {
    let file = File::open(RULES_INPUT)?;
    let reader = BufReader::new(file);

    reader
        .lines()
        .map(|line| {
            let line = line?;
            let (num1, num2) = line.split_once('|').unwrap();
            Ok((num1.parse().unwrap(), num2.parse().unwrap()))
        })
        .collect::<Result<HashSet<(usize, usize)>>>()
}

fn read_updates() -> Result<Vec<Vec<usize>>> {
    let file = File::open(UPDATES_INPUT)?;
    let reader = BufReader::new(file);

    reader
        .lines()
        .map(|line| {
            Ok(line
                .unwrap()
                .split(",")
                .map(|num| num.parse::<usize>().unwrap())
                .collect::<Vec<usize>>())
        })
        .collect::<Result<Vec<Vec<usize>>>>()
}
