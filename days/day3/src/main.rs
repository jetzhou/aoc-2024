use regex::Regex;
use std::fs::read_to_string;
use std::time::Instant;

const INPUT_FILE: &str = "./days/day3/input.txt";

fn main() {
    let start: Instant = Instant::now();
    let input = read_to_string(INPUT_FILE).unwrap();
    let result = part2(&input);
    println!("result: {result}");
    println!("Time: {:?}", start.elapsed());
}

#[allow(dead_code)]
fn part1(input: &str) -> usize {
    find_sum(input)
}

#[allow(dead_code)]
fn part2(input: &str) -> usize {
    let mut sum: usize = 0;

    let mut ptr: usize = 0;
    let mut counting: bool = true;
    let mut ended: bool = false;
    while !ended {
        // println!("****************");
        // println!("looping through: ptr={ptr}, counting={counting}");
        let needle = if counting { "don't()" } else { "do()" };
        let haystack = &input[ptr..];

        if let Some(needle_index) = haystack.find(needle) {
            // println!("found {needle} at {needle_index}");
            if counting {
                sum += find_sum(&input[ptr..(ptr + needle_index)]);
            }
            ptr += needle_index;
            counting = !counting;
        } else {
            // println!("did not find do or don't");
            if counting {
                sum += find_sum(&input[ptr..]);
            }
            ended = true;
        }
    }
    sum
}

fn find_sum(input: &str) -> usize {
    let re = Regex::new(r"mul\((?<num1>\d{1,3}),(?<num2>\d{1,3})\)").unwrap();
    let mut sum: usize = 0;

    for capture in re.captures_iter(input) {
        let num1: usize = capture["num1"].parse().unwrap();
        let num2: usize = capture["num2"].parse().unwrap();
        sum += num1 * num2;
    }
    sum
}
