use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Instant;
use std::usize;

const INPUT: &str = include_str!("../input.txt");
const GRID: (usize, usize) = (70_usize, 70_usize);
const UP_TO_LINE: usize = 1024_usize;
// const INPUT: &str = include_str!("../example.txt");
// const GRID: (usize, usize) = (6_usize, 6_usize);
// const UP_TO_LINE: usize = 12_usize;

fn main() {
    let start = Instant::now();
    println!("Result for part 1: {:?}", part_1());
    println!("Elapsed time: {:?}", start.elapsed());

    let start = Instant::now();
    println!("Result for part 2: {:?}", part_2());
    println!("Elapsed time: {:?}", start.elapsed());
}

fn part_1() -> usize {
    let obstacles = read_input::<HashSet<Coord>>(UP_TO_LINE);
    match bfs((0, 0), GRID, &obstacles) {
        Some(s) => s,
        None => panic!("Couldn't find the exit"),
    }
}

fn part_2() -> Coord {
    let all_obstacles = read_input::<Vec<Coord>>(usize::MAX);
    let mut obstacles = HashSet::<Coord>::new();

    let first_no_path = all_obstacles
        .into_iter()
        .enumerate()
        .find_map(|(i, obstacle)| {
            obstacles.insert(obstacle);

            if i < UP_TO_LINE {
                return None;
            }

            if bfs((0, 0), GRID, &obstacles).is_none() {
                Some(obstacle)
            } else {
                None
            }
        });

    first_no_path.expect("Couldn't find a place with no path")
}

fn bfs(start: Coord, end: Coord, obstacles: &HashSet<Coord>) -> Option<usize> {
    let mut visited = HashMap::<Coord, usize>::new();
    visited.insert(start, 0);

    let mut queue = VecDeque::<Coord>::new();
    queue.push_back(start);

    while let Some(curr) = queue.pop_front() {
        if curr == end {
            return visited.get(&curr).copied();
        } else {
            for neighbor in get_neighbors(curr, end.0, end.1) {
                if !visited.contains_key(&neighbor) && !obstacles.contains(&neighbor) {
                    visited.insert(
                        neighbor,
                        visited.get(&curr).expect("Should always have a value") + 1,
                    );
                    queue.push_back(neighbor);
                }
            }
        }
    }
    None
}

type Coord = (usize, usize);

fn get_neighbors(node: Coord, max_x: usize, max_y: usize) -> Vec<Coord> {
    [
        (node.0.checked_sub(1), Some(node.1)),
        (node.0.checked_add(1), Some(node.1)),
        (Some(node.0), node.1.checked_sub(1)),
        (Some(node.0), node.1.checked_add(1)),
    ]
    .iter()
    .filter_map(|(x, y)| {
        if x.is_some_and(|x| x <= max_x) && y.is_some_and(|y| y <= max_y) {
            x.zip(*y)
        } else {
            None
        }
    })
    .collect()
}

fn read_input<T>(up_to_line: usize) -> T
where
    T: FromIterator<Coord>,
{
    INPUT
        .lines()
        .take(up_to_line)
        .map(|l| {
            let (x, y) = match l.split_once(",") {
                Some(coord) => coord,
                None => panic!("Let there be commas!"),
            };
            (x.parse().unwrap(), y.parse().unwrap())
        })
        .collect::<T>()
}
