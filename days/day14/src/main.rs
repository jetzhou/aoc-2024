use regex::Regex;
use std::array::from_fn;
use std::fs::read_to_string;
use std::io::stdin;
use std::time::Instant;

const INPUT: &str = "./days/day14/input.txt";
const WIDTH: usize = 101;
const HEIGHT: usize = 103;

// const INPUT: &str = "./days/day14/example.txt";
// const WIDTH: usize = 11;
// const HEIGHT: usize = 7;

fn main() {
    let start = Instant::now();
    println!("Result for part 1: {}", part_1());
    println!("Elapsed time: {:?}", start.elapsed());

    let start = Instant::now();
    println!("Result for part 2: {}", part_2());
    println!("Elapsed time: {:?}", start.elapsed());
}

fn part_1() -> usize {
    let space = read_input();
    let space = step(&space, 0, 100);
    let mut quadrants = [0, 0, 0, 0];
    for x in 0..WIDTH {
        for y in 0..HEIGHT {
            let count = space[x][y].len();
            if x < WIDTH / 2 && y < HEIGHT / 2 {
                quadrants[0] += count;
            } else if x > WIDTH / 2 && y < HEIGHT / 2 {
                quadrants[1] += count;
            } else if x < WIDTH / 2 && y > HEIGHT / 2 {
                quadrants[2] += count;
            } else if x > WIDTH / 2 && y > HEIGHT / 2 {
                quadrants[3] += count;
            }
        }
    }
    quadrants.iter().product()
}

fn part_2() -> usize {
    let mut space = read_input();
    for from in 0..10000 {
        space = step(&space, from, from + 1);
        if find_consecutive(&space) {
            print_space(&space);
            println!("Found after {} steps", from + 1);
            return from + 1;
        }
    }
    0
}

fn find_consecutive(space: &[[Vec<Robot>; HEIGHT]; WIDTH]) -> bool {
    for y in 0..HEIGHT {
        for x in 0..(WIDTH - 7) {
            let row_of_7 = [
                &space[x][y],
                &space[x + 1][y],
                &space[x + 2][y],
                &space[x + 3][y],
                &space[x + 4][y],
                &space[x + 5][y],
                &space[x + 6][y],
            ];
            if row_of_7.iter().all(|v| !v.is_empty()) {
                return true;
            }
        }
    }
    return false;
}

fn print_space(space: &[[Vec<Robot>; HEIGHT]; WIDTH]) {
    let print = (0..HEIGHT)
        .map(|y| {
            (0..WIDTH)
                .map(|x| {
                    if space[x][y].is_empty() {
                        format!(".")
                    } else {
                        format!("{}", space[x][y].len())
                    }
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");

    println!("{}", print);
}

fn step(
    space: &[[Vec<Robot>; HEIGHT]; WIDTH],
    from: usize,
    to: usize,
) -> [[Vec<Robot>; HEIGHT]; WIDTH] {
    let mut stepped = from_fn(|_| from_fn(|_| Vec::<Robot>::new()));

    for x in 0..WIDTH {
        for y in 0..HEIGHT {
            for robot in &space[x][y] {
                let (new_x, new_y) = if robot.clock != from {
                    (x, y)
                } else {
                    (
                        calculate_new_position(x, robot.v_x, from, to, WIDTH),
                        calculate_new_position(y, robot.v_y, from, to, HEIGHT),
                    )
                };
                stepped[new_x][new_y].push(Robot {
                    v_x: robot.v_x,
                    v_y: robot.v_y,
                    clock: to,
                })
            }
        }
    }

    stepped
}

fn calculate_new_position(i: usize, v: i16, from: usize, to: usize, len: usize) -> usize {
    let i_signed = i as isize;
    let len_signed = len as isize;
    let delta = (to - from) as isize;

    let new_i_signed = i_signed + (v as isize) * delta;

    // Handle wrapping
    ((new_i_signed % len_signed + len_signed) % len_signed) as usize
}

#[derive(Debug)]
struct Robot {
    clock: usize,
    v_x: i16,
    v_y: i16,
}

fn read_input() -> [[Vec<Robot>; HEIGHT]; WIDTH] {
    let mut space = from_fn(|_| from_fn(|_| Vec::<Robot>::new()));
    let re = Regex::new(r"p=(?<x>\d+),(?<y>\d+) v=(?<v_x>-?\d+),(?<v_y>-?\d+)").unwrap();
    let str = read_to_string(INPUT).unwrap();

    for capture in re.captures_iter(&str) {
        let x = capture["x"].parse::<usize>().unwrap();
        let y = capture["y"].parse::<usize>().unwrap();
        let robot = Robot {
            v_x: capture["v_x"].parse::<i16>().unwrap(),
            v_y: capture["v_y"].parse::<i16>().unwrap(),
            clock: 0,
        };
        space[x][y].push(robot);
    }

    space
}
