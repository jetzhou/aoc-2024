use crossbeam::thread;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::time::Instant;

const INPUT: &str = "./days/day4/input.txt";
const XMAS: (char, char, char, char) = ('X', 'M', 'A', 'S');
const SAMX: (char, char, char, char) = ('S', 'A', 'M', 'X');

fn main() {
    let start: Instant = Instant::now();

    let matrix = match read_file_to_vec(INPUT) {
        Ok(ret) => ret,
        Err(e) => {
            println!("Error reading file: {}", e);
            return;
        }
    };
    let result = part2(&matrix);

    println!("result: {result}");
    println!("Time: {:?}", start.elapsed());
}

#[allow(dead_code)]
fn part1(matrix: &Vec<Vec<char>>) -> usize {
    thread::scope(|s| {
        let heng = s.spawn(|_| count_heng(&matrix));
        let shu = s.spawn(|_| count_shu(&matrix));
        let pie = s.spawn(|_| count_pie(&matrix));
        let na = s.spawn(|_| count_na(&matrix));

        heng.join().unwrap() + shu.join().unwrap() + pie.join().unwrap() + na.join().unwrap()
    })
    .unwrap()
}

#[allow(dead_code)]
fn part2(matrix: &Vec<Vec<char>>) -> usize {
    let mut count = 0;
    for i in 1..matrix.len() - 1 {
        let heng = matrix.get(i).unwrap();
        for j in 1..heng.len() - 1 {
            if matrix[i][j] == 'A' {
                let top_left = matrix[i - 1][j - 1];
                let top_right = matrix[i - 1][j + 1];
                let bottom_left = matrix[i + 1][j - 1];
                let bottom_right = matrix[i + 1][j + 1];
                if ((top_left, bottom_right) == ('M', 'S')
                    || (top_left, bottom_right) == ('S', 'M'))
                    && ((top_right, bottom_left) == ('M', 'S')
                        || (top_right, bottom_left) == ('S', 'M'))
                {
                    count += 1;
                }
            }
        }
    }
    count
}

fn count_heng(matrix: &Vec<Vec<char>>) -> usize {
    let mut count = 0;
    for i in 0..matrix.len() {
        let heng = matrix.get(i).unwrap();
        for j in 0..heng.len() - 3 {
            let word = (
                matrix[i][j],
                matrix[i][j + 1],
                matrix[i][j + 2],
                matrix[i][j + 3],
            );
            if word == XMAS || word == SAMX {
                count += 1;
            }
        }
    }
    count
}

fn count_shu(matrix: &Vec<Vec<char>>) -> usize {
    let mut count = 0;
    for i in 0..matrix.len() - 3 {
        let heng = matrix.get(i).unwrap();
        for j in 0..heng.len() {
            let word = (
                matrix[i][j],
                matrix[i + 1][j],
                matrix[i + 2][j],
                matrix[i + 3][j],
            );
            if word == XMAS || word == SAMX {
                count += 1;
            }
        }
    }
    count
}

fn count_pie(matrix: &Vec<Vec<char>>) -> usize {
    let mut count = 0;
    for i in 3..matrix.len() {
        let heng = matrix.get(i).unwrap();
        for j in 0..heng.len() - 3 {
            let word = (
                matrix[i][j],
                matrix[i - 1][j + 1],
                matrix[i - 2][j + 2],
                matrix[i - 3][j + 3],
            );
            if word == XMAS || word == SAMX {
                count += 1;
            }
        }
    }
    count
}

fn count_na(matrix: &Vec<Vec<char>>) -> usize {
    let mut count = 0;
    for i in 0..matrix.len() - 3 {
        let heng = matrix.get(i).unwrap();
        for j in 0..heng.len() - 3 {
            let word = (
                matrix[i][j],
                matrix[i + 1][j + 1],
                matrix[i + 2][j + 2],
                matrix[i + 3][j + 3],
            );
            if word == XMAS || word == SAMX {
                count += 1;
            }
        }
    }
    count
}

fn read_file_to_vec(filename: &str) -> io::Result<Vec<Vec<char>>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);

    // Read lines and convert them to vectors of chars
    let result = reader
        .lines()
        .map(|line| line.map(|l| l.chars().collect()))
        .collect::<io::Result<Vec<Vec<char>>>>();

    result
}
