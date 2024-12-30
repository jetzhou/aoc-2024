use std::borrow::BorrowMut;
use std::collections::HashMap;
use std::fs::read_to_string;
use std::time::Instant;

const INPUT: &str = "./days/day11/input.txt";

fn main() {
    let mut stones = read_input();
    let start = Instant::now();
    println!("Result for part 1: {}", part1(&mut stones));
    println!("Elapsed time: {:?}", start.elapsed());

    let mut stones = read_input();
    let start = Instant::now();
    println!("Result for part 2: {}", part2(&mut stones));
    println!("Elapsed time: {:?}", start.elapsed());
}

fn part1(stones: &mut Vec<Stone>) -> usize {
    let mut size = 0;
    for stone in stones {
        stone.blink(25);
        size += stone.size();
    }
    size
}

fn part2(stones: &mut Vec<Stone>) -> usize {
    let mut uniques = HashMap::<usize, usize>::new();

    for stone in stones {
        let num = stone.num;
        *uniques.entry(num).or_insert(0) += 1;
    }

    for i in 0..75 {
        let mut updates = HashMap::<usize, usize>::new();

        for (&num, &count) in &uniques {
            for splitted in split(num) {
                *updates.entry(splitted).or_insert(0) += count;
            }
        }

        uniques = updates;
    }

    uniques.values().sum()
}

fn split(num: usize) -> Vec<usize> {
    if num == 0 {
        vec![1]
    } else if num.to_string().len() % 2 == 0 {
        let str = num.to_string();
        let (num1, num2) = str.split_at(str.len() / 2);
        vec![num1.parse().unwrap(), num2.parse().unwrap()]
    } else {
        vec![num * 2024]
    }
}

struct Stone {
    num: usize,
    split_stone_1: Option<Box<Self>>,
    split_stone_2: Option<Box<Self>>,
}

impl std::fmt::Debug for Stone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.num)
    }
}

impl Stone {
    fn new(num: usize) -> Self {
        Self {
            num,
            split_stone_1: None,
            split_stone_2: None,
        }
    }

    fn flatten(&self) -> Vec<Self> {
        match (&self.split_stone_1, &self.split_stone_2) {
            (Some(stone1), Some(stone2)) => {
                let mut stones = Vec::<Stone>::new();
                stones.extend(stone1.flatten());
                stones.extend(stone2.flatten());
                stones
            }
            _ => vec![Stone::new(self.num)],
        }
    }

    fn blink(&mut self, times: u32) {
        for i in 0..times {
            self.split();
        }
    }

    fn split(&mut self) {
        match (&mut self.split_stone_1, &mut self.split_stone_2) {
            (Some(stone1), Some(stone2)) => {
                stone1.split();
                stone2.split();
            }
            _ => {
                if self.num == 0 {
                    self.num = 1;
                } else if self.num.to_string().len() % 2 == 0 {
                    let num_string = self.num.to_string();
                    let (num1, num2) = num_string.split_at(num_string.len() / 2);
                    self.split_stone_1 = Some(Box::new(Stone::new(num1.parse().unwrap())));
                    self.split_stone_2 = Some(Box::new(Stone::new(num2.parse().unwrap())));
                } else {
                    self.num *= 2024;
                }
            }
        }
    }

    fn size(&self) -> usize {
        match (&self.split_stone_1, &self.split_stone_2) {
            (Some(stone1), Some(stone2)) => stone1.size() + stone2.size(),
            _ => 1,
        }
    }
}

fn read_input() -> Vec<Stone> {
    let str = match read_to_string(INPUT) {
        Ok(s) => s,
        Err(e) => panic!("Unable to read file: {:?}", e),
    };
    str.trim()
        .split(" ")
        .map(|n| Stone::new(n.parse().unwrap()))
        .collect()
}
