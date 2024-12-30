use colored::Colorize;
use std::collections::HashSet;
use std::fmt;
use std::fs::read_to_string;
use std::time::Instant;

const INPUT: &str = "./days/day10/input.txt";

fn main() {
    let map = read_input();

    let start = Instant::now();
    println!("Result for part 1: {}", part1(&map));
    println!("Elapsed time: {:?}", start.elapsed());

    let start = Instant::now();
    println!("Result for part 2: {}", part2(&map));
    println!("Elapsed time: {:?}", start.elapsed());
}

fn part1(map: &Vec<Vec<u32>>) -> usize {
    let mut zeros = Vec::<Location>::new();
    for i in 0..map.len() {
        for j in 0..map[0].len() {
            if map[i][j] == 0 {
                zeros.push(Location { i, j });
            }
        }
    }

    let mut sum = 0;
    for zero in zeros {
        let mut paths = paths_to(&map, &zero, 9);
        // for (i, path) in paths.iter().enumerate() {
        //     println!("****************************************");
        //     println!("Path {i}:");
        //     highlight_path(&map, &path);
        //     println!("****************************************");
        // }

        let score = paths
            .iter_mut()
            .filter_map(|p| p.pop())
            .collect::<HashSet<Location>>()
            .len();
        sum += score;
    }

    sum
}

fn part2(map: &Vec<Vec<u32>>) -> usize {
    let mut zeros = Vec::<Location>::new();
    for i in 0..map.len() {
        for j in 0..map[0].len() {
            if map[i][j] == 0 {
                zeros.push(Location { i, j });
            }
        }
    }

    let mut sum = 0;
    for zero in zeros {
        let paths = paths_to(&map, &zero, 9);
        sum += paths.len();
    }

    sum
}

fn paths_to(map: &Vec<Vec<u32>>, loc: &Location, target: u32) -> Vec<Vec<Location>> {
    let max_i = map.len();
    let max_j = map[0].len();

    let mut paths = Vec::<Vec<Location>>::new();
    let height = map[loc.i][loc.j];
    if height == target {
        paths.push(vec![*loc]);
    } else {
        let neighbors = loc.get_neighbors(max_i, max_j);
        for neighbor in neighbors {
            if height + 1 == map[neighbor.i][neighbor.j] {
                let neighbor_paths = paths_to(&map, &neighbor, target);
                for mut path in neighbor_paths {
                    path.insert(0, *loc);
                    paths.push(path);
                }
            }
        }
    }
    paths
}

#[derive(Debug, Eq, PartialEq, Clone, Copy, Hash)]
struct Location {
    i: usize,
    j: usize,
}

impl Location {
    fn from(i: Option<usize>, j: Option<usize>, max_i: usize, max_j: usize) -> Option<Self> {
        match (i, j) {
            (Some(i), Some(j)) if i < max_i && j < max_j => Some(Self { i, j }),
            _ => None,
        }
    }

    fn get_neighbors(&self, max_i: usize, max_j: usize) -> HashSet<Location> {
        [
            Location::from(self.i.checked_sub(1), Some(self.j), max_i, max_j),
            Location::from(self.i.checked_add(1), Some(self.j), max_i, max_j),
            Location::from(Some(self.i), self.j.checked_sub(1), max_i, max_j),
            Location::from(Some(self.i), self.j.checked_add(1), max_i, max_j),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

impl Ord for Location {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.i.cmp(&other.i).then_with(|| self.j.cmp(&other.j))
    }
}

impl PartialOrd for Location {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(&other))
    }
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.i, self.j)
    }
}

fn read_input() -> Vec<Vec<u32>> {
    let str = match read_to_string(INPUT) {
        Ok(s) => s,
        Err(e) => panic!("Unable to read file: {:?}", e),
    };

    str.lines()
        .map(|l| l.chars().map(|c| c.to_digit(10).unwrap()).collect())
        .collect()
}

fn highlight_path(map: &Vec<Vec<u32>>, path: &Vec<Location>) {
    let set: HashSet<Location> = path.iter().cloned().collect();
    let output = map
        .iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(|(j, d)| {
                    if set.contains(&Location { i, j }) {
                        format!("{}", d.to_string().red())
                    } else {
                        format!("{}", d)
                    }
                })
                .collect::<Vec<_>>()
                .join("")
        })
        .collect::<Vec<_>>()
        .join("\n");

    println!("{}", output);
}
