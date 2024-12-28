use std::fs::File;
use std::io::{self, BufRead, BufReader, Error};
use std::time::Instant;

const INPUT: &str = "./days/day7/input.txt";

fn main() {
    let start: Instant = Instant::now();
    let result = part1_and_2();
    println!("result: {:?}", result);
    println!("Time: {:?}", start.elapsed());
}

fn part1_and_2() -> Result<usize, Error> {
    let file = File::open(INPUT)?;
    let reader = BufReader::new(file);

    let mut sum = 0;
    for line in reader.lines() {
        let line = line?;
        let (target, nums) = line.split_once(":").unwrap();
        let target = target.parse::<usize>().unwrap();
        let nums: Vec<usize> = nums
            .trim()
            .split(" ")
            .map(|n| n.parse::<usize>().unwrap())
            .collect();
        if solvable(target, &nums) {
            sum += target;
        }
    }

    Ok(sum)
}

fn solvable(target: usize, nums: &[usize]) -> bool {
    // println!("Testing with target: {target}, nums: {:?}", nums);
    if nums.len() < 2 {
        panic!("Unexpected number of nums passed in");
    } else if (nums.len() == 2) {
        let num1 = nums[0];
        let num2 = nums[1];
        return num1 + num2 == target
            || num1 * num2 == target
            || num1 * (10 as usize).pow(num_digits(num2)) + num2 == target;
    } else {
        let last_num = match nums.last() {
            Some(n) => *n,
            None => panic!("Pulling off nonexistent tail number"),
        };
        let sum_is_possible = target > last_num;
        let product_is_possible = target % last_num == 0;
        let concat_is_possible = target > last_num
            && (target - last_num) % ((10 as usize).pow(num_digits(last_num))) == 0;

        // println!("sum_is_possible: {sum_is_possible}, product_is_possible: {product_is_possible}, concat_is_possible: {concat_is_possible}");

        let remaining_nums = &nums[0..nums.len() - 1];
        return (sum_is_possible && solvable(target - last_num, remaining_nums))
            || (product_is_possible && solvable(target / last_num, remaining_nums))
            || (concat_is_possible
                && solvable(
                    (target - last_num) / ((10 as usize).pow(num_digits(last_num))),
                    remaining_nums,
                ));
    }
}

fn num_digits(n: usize) -> u32 {
    if n == 0 {
        1
    } else {
        (n as f64).log10().floor() as u32 + 1
    }
}
