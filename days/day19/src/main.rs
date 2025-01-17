use std::collections::HashMap;
use std::time::Instant;

const TOWELS: &str = include_str!("../input/towels.txt");
const DESIGNS: &str = include_str!("../input/designs.txt");

fn main() {
    let start = Instant::now();
    println!("Result for part 1: {}", part_1());
    println!("Elapsed time: {:?}", start.elapsed());

    let start = Instant::now();
    println!("Result for part 2: {}", part_2());
    println!("Elapsed time: {:?}", start.elapsed());
}

fn part_1() -> usize {
    let towels = TOWELS.trim().split(", ").collect::<Vec<_>>();
    let mut cache = HashMap::<&str, bool>::new();
    DESIGNS
        .lines()
        .filter(|&design| can_make_design(design, &towels, &mut cache))
        .count()
}

fn part_2() -> usize {
    let towels = TOWELS.trim().split(", ").collect::<Vec<_>>();
    let mut cache = HashMap::<&str, usize>::new();
    DESIGNS
        .lines()
        .map(|design| ways_to_make_design(design, &towels, &mut cache))
        .sum()
}

fn can_make_design<'a>(
    design: &'a str,
    towels: &[&'a str],
    cache: &mut HashMap<&'a str, bool>,
) -> bool {
    if let Some(&cached_result) = cache.get(design) {
        return cached_result;
    }

    let result = towels.iter().any(|&towel| {
        if design == towel {
            true
        } else if !design.starts_with(towel) {
            false
        } else {
            can_make_design(&design[towel.len()..], towels, cache)
        }
    });

    cache.insert(design, result);
    result
}

fn ways_to_make_design<'a>(
    design: &'a str,
    towels: &[&'a str],
    cache: &mut HashMap<&'a str, usize>,
) -> usize {
    if let Some(&cached_result) = cache.get(design) {
        return cached_result;
    }

    let result = towels
        .iter()
        .map(|&towel| {
            if design == towel {
                1
            } else if !design.starts_with(towel) {
                0
            } else {
                ways_to_make_design(&design[towel.len()..], towels, cache)
            }
        })
        .sum();

    cache.insert(design, result);
    result
}
