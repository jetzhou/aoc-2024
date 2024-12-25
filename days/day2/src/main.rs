use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::process::abort;
use std::time::Instant;

const INPUT_FILE: &str = "./days/day2/input.txt";

fn main() {
    let start: Instant = Instant::now();
    let result = part2();
    println!("result: {result}");
    println!("Time: {:?}", start.elapsed());
}

fn part1() -> usize {
    let mut count: usize = 0;
    let lines = match read_lines(INPUT_FILE) {
        Ok(lines) => lines,
        Err(e) => {
            println!("Error: {:?}", e);
            abort();
        }
    };
    for line in lines.flatten() {
        let nums = parse_line(&line);
        let violations = check_safety(&nums, None);
        if violations.len() == 0 {
            count += 1;
        }
    }
    count
}

fn part2() -> usize {
    let mut count: usize = 0;
    let lines = match read_lines(INPUT_FILE) {
        Ok(lines) => lines,
        Err(e) => {
            println!("Error: {:?}", e);
            abort();
        }
    };
    for line in lines.flatten() {
        let nums = parse_line(&line);
        let violations = check_safety(&nums, None);
        match violations.len() {
            0 => count += 1,
            1 => {
                let violation = violations.get(0).unwrap();
                let i = violation.index;
                if i == 0 || remove_and_check_safety(&nums, violation.index, violation.prev_diff) {
                    count += 1;
                }
            }
            2 => {
                let violation1 = violations.get(0).unwrap();
                let violation2 = violations.get(1).unwrap();
                if violation1.index + 1 != violation2.index {
                    continue;
                }
                if violation1.index > 0
                    && remove_and_check_safety(&nums, violation1.index, violation1.prev_diff)
                {
                    count += 1;
                } else if remove_and_check_safety(&nums, violation2.index, violation2.prev_diff) {
                    count += 1;
                }
            }
            _ => (),
        }
    }
    count
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

fn parse_line(line: &str) -> Vec<isize> {
    line.split(' ')
        .filter_map(|n| n.parse::<isize>().ok())
        .collect()
}

struct Violation {
    prev_diff: Option<isize>,
    index: usize,
}

fn remove_and_check_safety(nums: &Vec<isize>, index: usize, prev_diff: Option<isize>) -> bool {
    // println!("trying remove and check");
    // println!("{:?}", nums);
    // println!("index: {index}, prev_diff: {:?}", prev_diff);
    let nums_to_check = vec![*nums.get(index - 1).unwrap(), *nums.get(index + 1).unwrap()];
    return check_safety(&nums_to_check, prev_diff).len() == 0;
}

fn check_safety(nums: &Vec<isize>, init_diff: Option<isize>) -> Vec<Violation> {
    if nums.len() < 2 {
        abort()
    }

    let mut violations: Vec<Violation> = Vec::new();

    let mut prev_diff: Option<isize> = init_diff;
    for (index, window) in nums.windows(2).enumerate() {
        if let [i, j] = window {
            let diff = *i - *j;
            // increase too large or no increase
            if diff == 0 || diff.abs() > 3 {
                violations.push(Violation { prev_diff, index })
            // direction change
            } else if let Some(prev) = prev_diff {
                if prev * diff < 0 {
                    violations.push(Violation { prev_diff, index });
                }
            }
            prev_diff = Some(diff);
        }
    }
    violations
}
