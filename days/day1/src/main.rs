use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::time::Instant;

fn main() {
    let start = Instant::now();
    day1();
    println!("Time: {:?}", start.elapsed());
}

fn day1() {
    let mut sum = 0;
    let mut col1: BinaryHeap<i32> = BinaryHeap::new();
    let mut col2: BinaryHeap<i32> = BinaryHeap::new();

    let mut similarity = 0;
    let mut count1: HashMap<i32, i32> = HashMap::new();
    let mut count2: HashMap<i32, i32> = HashMap::new();

    let filename = "./days/day1/input.txt";
    let lines = match read_lines(filename) {
        Ok(lines) => lines,
        Err(e) => {
            println!("An error occurred: {}", e);
            return;
        }
    };

    for line in lines.flatten() {
        let (num1, num2) = match line.split_once("   ") {
            Some((num1, num2)) => (num1.parse().unwrap(), num2.parse().unwrap()),
            None => {
                println!("Invalid input: {}", line);
                continue;
            }
        };

        col1.push(num1);
        col2.push(num2);

        *count1.entry(num1).or_insert(0) += 1;
        *count2.entry(num2).or_insert(0) += 1;
    }

    assert_eq!(col1.len(), col2.len());
    loop {
        let n1 = col1.pop();
        let n2 = col2.pop();
        match (n1, n2) {
            (Some(n1), Some(n2)) => {
                sum += (n1 - n2).abs();
            }
            _ => {
                break;
            }
        }
    }
    println!("Sum of differences: {}", sum);

    for (num, count_col1) in count1.iter() {
        if let Some(count_col2) = count2.get(num) {
            similarity += num * count_col2 * count_col1;
        }
    }
    println!("Similarity: {}", similarity);
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
