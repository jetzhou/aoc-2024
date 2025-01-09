use std::collections::VecDeque;
use std::fmt;
use std::fs::read_to_string;
use std::time::Instant;

const INPUT_DIR: &str = "./days/day15/input";

fn main() {
    let start = Instant::now();
    println!("Result for part 1: {}", part_1());
    println!("Elapsed time: {:?}", start.elapsed());

    let start = Instant::now();
    println!("Result for part 2: {}", part_2());
    println!("Elapsed time: {:?}", start.elapsed());
}

fn part_1() -> usize {
    let (map, moves) = &mut read_input();
    let mut loc = find_fish(&map);

    // println!("Initial state:");
    while !moves.is_empty() {
        let dir = moves.pop_front().unwrap();
        // print_map(&map);
        // println!("\nMove {}:", dir);

        loc = match make_move(map, loc, dir) {
            Some(l) => l,
            None => loc,
        };
    }
    compute_sum(&map)
}

fn part_2() -> usize {
    let (map, moves) = &mut read_input_2();
    let mut loc = find_fish(&map);

    // println!("Initial state:");
    while !moves.is_empty() {
        let dir = moves.pop_front().unwrap();
        // print_map(&map);
        // println!("\nMove {}:", dir);

        loc = match make_move(map, loc, dir) {
            Some(l) => l,
            None => loc,
        };
    }
    compute_sum(&map)
}

fn compute_sum(map: &Vec<Vec<char>>) -> usize {
    map.iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(|(j, c)| {
                    if ['O', '['].contains(c) {
                        100 * i + j
                    } else {
                        0
                    }
                })
                .sum::<usize>()
        })
        .sum()
}

fn print_map(map: &Vec<Vec<char>>) {
    let str = map
        .iter()
        .map(|row| row.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    println!("{}", str);
}

fn find_fish(map: &Vec<Vec<char>>) -> (usize, usize) {
    for (i, row) in map.iter().enumerate() {
        for (j, c) in row.iter().enumerate() {
            if *c == '@' {
                return (i, j);
            }
        }
    }
    panic!("where did the fish go?");
}

fn make_move(map: &mut Vec<Vec<char>>, curr: (usize, usize), dir: char) -> Option<(usize, usize)> {
    let next = match dir {
        '^' => (curr.0 - 1, curr.1),
        '>' => (curr.0, curr.1 + 1),
        'v' => (curr.0 + 1, curr.1),
        '<' => (curr.0, curr.1 - 1),
        _ => panic!("what is this"),
    };

    let can_move = match map[next.0][next.1] {
        '#' => false,
        '.' => true,
        'O' => make_move(map, next, dir).is_some(),
        '[' => make_big_move(map, next, dir),
        ']' => make_big_move(map, (next.0, next.1 - 1), dir),
        _ => panic!("Unknown char"),
    };
    if can_move {
        map[next.0][next.1] = map[curr.0][curr.1];
        map[curr.0][curr.1] = '.';
        Some(next)
    } else {
        None
    }
}

fn make_big_move(map: &mut Vec<Vec<char>>, curr: (usize, usize), dir: char) -> bool {
    if dir == '>' {
        let can_move = match map[curr.0][curr.1 + 2] {
            '.' => true,
            '#' => false,
            '[' => make_big_move(map, (curr.0, curr.1 + 2), dir),
            _ => panic!("Impossible char: {}", map[curr.0][curr.1 + 2]),
        };
        if can_move {
            map[curr.0][curr.1] = '.';
            map[curr.0][curr.1 + 1] = '[';
            map[curr.0][curr.1 + 2] = ']';
        }
        return can_move;
    } else if dir == '<' {
        let can_move = match map[curr.0][curr.1 - 1] {
            '.' => true,
            '#' => false,
            ']' => make_big_move(map, (curr.0, curr.1 - 2), dir),
            _ => panic!("Impossible char: {}", map[curr.0][curr.1 - 1]),
        };
        if can_move {
            map[curr.0][curr.1 - 1] = '[';
            map[curr.0][curr.1] = ']';
            map[curr.0][curr.1 + 1] = '.';
        }
        return can_move;
    } else if dir == '^' {
        let next_spot = (map[curr.0 - 1][curr.1], map[curr.0 - 1][curr.1 + 1]);
        let can_move = match next_spot {
            ('.', '.') => true,
            ('#', _) | (_, '#') => false,
            ('[', ']') => make_big_move(map, (curr.0 - 1, curr.1), dir),
            (']', '.') => make_big_move(map, (curr.0 - 1, curr.1 - 1), dir),
            ('.', '[') => make_big_move(map, (curr.0 - 1, curr.1 + 1), dir),
            (']', '[') => {
                let save_point = map.clone();
                let left_can_move = make_big_move(map, (curr.0 - 1, curr.1 - 1), dir);
                let right_can_move = make_big_move(map, (curr.0 - 1, curr.1 + 1), dir);
                if !left_can_move || !right_can_move {
                    *map = save_point;
                }
                left_can_move && right_can_move
            }
            _ => panic!("Don't believe this is possible"),
        };
        if can_move {
            map[curr.0][curr.1] = '.';
            map[curr.0][curr.1 + 1] = '.';
            map[curr.0 - 1][curr.1] = '[';
            map[curr.0 - 1][curr.1 + 1] = ']';
        }
        return can_move;
    } else if dir == 'v' {
        let next_spot = [map[curr.0 + 1][curr.1], map[curr.0 + 1][curr.1 + 1]]
            .into_iter()
            .collect::<String>();
        let can_move = match next_spot.as_str() {
            ".." => true,
            "##" | "#." | "#[" | "#]" | ".#" | "[#" | "]#" => false,
            "[]" => make_big_move(map, (curr.0 + 1, curr.1), dir),
            "]." => make_big_move(map, (curr.0 + 1, curr.1 - 1), dir),
            ".[" => make_big_move(map, (curr.0 + 1, curr.1 + 1), dir),
            "][" => {
                let save_point = map.clone();
                let left_can_move = make_big_move(map, (curr.0 + 1, curr.1 - 1), dir);
                let right_can_move = make_big_move(map, (curr.0 + 1, curr.1 + 1), dir);
                if !left_can_move || !right_can_move {
                    *map = save_point;
                }
                left_can_move && right_can_move
            }
            _ => panic!("Don't believe this is possible"),
        };
        if can_move {
            map[curr.0][curr.1] = '.';
            map[curr.0][curr.1 + 1] = '.';
            map[curr.0 + 1][curr.1] = '[';
            map[curr.0 + 1][curr.1 + 1] = ']';
        }
        return can_move;
    } else {
        panic!("What is this");
    }
}

fn read_input() -> (Vec<Vec<char>>, VecDeque<char>) {
    let map_input = read_to_string(format!("{}/map.txt", INPUT_DIR)).unwrap();
    let moves_input = read_to_string(format!("{}/moves.txt", INPUT_DIR)).unwrap();

    (
        map_input
            .lines()
            .map(|l| l.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        moves_input.replace("\n", "").chars().collect(),
    )
}

fn read_input_2() -> (Vec<Vec<char>>, VecDeque<char>) {
    let map_input = read_to_string(format!("{}/map.txt", INPUT_DIR)).unwrap();
    let moves_input = read_to_string(format!("{}/moves.txt", INPUT_DIR)).unwrap();

    (
        map_input
            .lines()
            .map(|l| {
                l.chars()
                    .flat_map(|c| match c {
                        '#' => "##".chars(),
                        'O' => "[]".chars(),
                        '.' => "..".chars(),
                        '@' => "@.".chars(),
                        _ => panic!("Unknown char"),
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>(),
        moves_input.replace("\n", "").chars().collect(),
    )
}
