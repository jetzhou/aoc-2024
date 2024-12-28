use rayon::ThreadPoolBuilder;
use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::available_parallelism;
use std::time::Instant;

const INPUT: &str = "./days/day6/input.txt";

fn main() {
    let start: Instant = Instant::now();

    let mut map = match read_file_to_vec(INPUT) {
        Ok(ret) => ret,
        Err(e) => {
            println!("Error reading file: {}", e);
            return;
        }
    };
    let starting_loc = match find_current_loc(&map) {
        Some(loc) => loc,
        None => {
            println!("Can't find an initial location!");
            return;
        }
    };

    let result = part2(&mut map, &starting_loc);
    println!("result: {result}");
    println!("Time: {:?}", start.elapsed());
}

fn part1(map: &mut Vec<Vec<char>>, starting_loc: &(usize, usize)) -> usize {
    step_through(map, &starting_loc);
    let mut count = 0;
    for i in 0..map.len() {
        for j in 0..map[0].len() {
            if map[i][j] == 'X' {
                count += 1;
            }
        }
    }
    count
}

fn part2(map: &Vec<Vec<char>>, starting_loc: &(usize, usize)) -> usize {
    let pool_size = available_parallelism().unwrap().get();
    let pool = ThreadPoolBuilder::new()
        .num_threads(pool_size)
        .build()
        .unwrap();

    let starting_loc = *starting_loc;
    let completed_map = step_through(&map, &starting_loc);

    let counter = Arc::new(AtomicUsize::new(0));
    pool.scope(|scope| {
        for i in 0..map.len() {
            for j in 0..map[0].len() {
                if (i, j) == starting_loc || map[i][j] == '#' || completed_map[i][j] != 'X' {
                    continue;
                }

                let counter = counter.clone();
                scope.spawn(move |_| {
                    let mut map_with_obstacle = map.clone();
                    map_with_obstacle[i][j] = '#';

                    let looped = contains_loop(&mut map_with_obstacle, &starting_loc);
                    if looped {
                        counter.fetch_add(1, Ordering::SeqCst);
                    }
                });
            }
        }
    });

    counter.load(Ordering::SeqCst)
}

fn step_through(map: &Vec<Vec<char>>, starting_loc: &(usize, usize)) -> Vec<Vec<char>> {
    let mut map_clone = map.clone();
    let mut loc = *starting_loc;
    loop {
        loc = match step(&mut map_clone, &loc) {
            Some(loc) => loc,
            None => break,
        };
    }
    return map_clone;
}

fn contains_loop(map: &mut Vec<Vec<char>>, starting_loc: &(usize, usize)) -> bool {
    let mut visited: Vec<Vec<HashSet<char>>> = vec![vec![HashSet::new(); map[0].len()]; map.len()];

    let mut loc = *starting_loc;
    loop {
        let dir = map[loc.0][loc.1];
        visited[loc.0][loc.1].insert(dir);
        loc = match step(map, &loc) {
            Some(loc) => {
                let new_dir = map[loc.0][loc.1];
                if visited[loc.0][loc.1].contains(&new_dir) {
                    break true;
                }
                loc
            }
            None => break false,
        };
    }
}

fn step(map: &mut Vec<Vec<char>>, current_loc: &(usize, usize)) -> Option<(usize, usize)> {
    let mut current_dir = map[current_loc.0][current_loc.1];
    let (next_dir, next_loc) = loop {
        let movement = get_movement(&current_dir);
        let next_loc = (
            isize::try_from(current_loc.0).unwrap() + movement.0,
            isize::try_from(current_loc.1).unwrap() + movement.1,
        );
        if !is_on_map(&map, &next_loc) {
            return None;
        }
        if map[usize::try_from(next_loc.0).unwrap()][usize::try_from(next_loc.1).unwrap()] == '#' {
            current_dir = make_turn(&current_dir);
        } else {
            break (
                current_dir,
                (
                    usize::try_from(next_loc.0).unwrap(),
                    usize::try_from(next_loc.1).unwrap(),
                ),
            );
        }
    };

    map[current_loc.0][current_loc.1] = 'X';
    map[next_loc.0][next_loc.1] = next_dir;

    Some(next_loc)
}

// fn find_rectangle(map: &Vec<Vec<char>>, loc: &(usize, usize)) -> Option<(usize, usize)> {
//     let print = (8, 2) == *loc;
//     if print {
//         println!("Attempting to find rectangle at {:?}", loc);
//     }

//     let dir = map[loc.0][loc.1];
//     let movement = get_movement(&dir);
//     let obstacle_loc = (
//         isize::try_from(loc.0).unwrap() + movement.0,
//         isize::try_from(loc.1).unwrap() + movement.1,
//     );
//     if print {
//         println!("dir is {:?}, and obstacle_loc is {:?}", dir, obstacle_loc);
//     }
//     if !is_on_map(&map, &obstacle_loc) {
//         if print {
//             println!("Not on map");
//         }
//         return None;
//     }

//     let obstacle_loc = (
//         usize::try_from(obstacle_loc.0).unwrap(),
//         usize::try_from(obstacle_loc.1).unwrap(),
//     );
//     if map[obstacle_loc.0][obstacle_loc.1] == '#' {
//         if print {
//             println!("Already an obstacle");
//         }
//         return None;
//     }

//     let found = match dir {
//         '^' => find_rectangle_for_up(&map, &obstacle_loc),
//         '>' => find_rectangle_for_right(&map, &obstacle_loc),
//         'v' => find_rectangle_for_down(&map, &obstacle_loc),
//         '<' => find_rectangle_for_left(&map, &obstacle_loc),
//         _ => {
//             panic!("Bad direction \"{dir}\" at {:?}", loc)
//         }
//     };

//     if found {
//         if print {
//             println!(
//                 "Found rectangle and returning obstacle at {:?}",
//                 obstacle_loc
//             );
//         }
//         return Some(obstacle_loc);
//     } else {
//         if print {
//             println!("Did not find rectangle");
//         }
//         return None;
//     }
// }

// fn find_rectangle_for_up(map: &Vec<Vec<char>>, loc: &(usize, usize)) -> bool {
//     let (mut i, mut j) = *loc;
//     i += 1;
//     let first = loop {
//         j += 1;
//         if j >= map[0].len() {
//             return false;
//         }
//         if map[i][j] == '#' {
//             break (i, j);
//         }
//     };
//     let second = loop {
//         i += 1;
//         if i >= map.len() {
//             return false;
//         }
//         // j is 1 at minimum
//         if map[i][first.1 - 1] == '#' {
//             break (i, first.1 - 1);
//         }
//     };
//     let third = {
//         if second.0 == 0 || loc.1 == 0 {
//             return false;
//         }
//         (second.0 - 1, loc.1 - 1)
//     };

//     map[third.0][third.1] == '#'
// }

// fn find_rectangle_for_right(map: &Vec<Vec<char>>, loc: &(usize, usize)) -> bool {
//     let (mut i, mut j) = *loc;
//     j -= 1;
//     let first = loop {
//         i += 1;
//         if i >= map.len() {
//             return false;
//         }
//         if map[i][j] == '#' {
//             break (i, j);
//         }
//     };
//     let second = loop {
//         j = match j.checked_sub(1) {
//             Some(j) => j,
//             None => {
//                 return false;
//             }
//         };
//         if map[first.0 - 1][j] == '#' {
//             break (first.0 - 1, j);
//         }
//     };
//     let third = {
//         if loc.0 == 0 || second.1 == map[0].len() - 1 {
//             return false;
//         }
//         (loc.0 - 1, second.1 + 1)
//     };

//     map[third.0][third.1] == '#'
// }

// fn find_rectangle_for_down(map: &Vec<Vec<char>>, loc: &(usize, usize)) -> bool {
//     let (mut i, mut j) = *loc;
//     i -= 1;
//     let first = loop {
//         j = match j.checked_sub(1) {
//             Some(j) => j,
//             None => {
//                 return false;
//             }
//         };
//         if map[i][j] == '#' {
//             break (i, j);
//         }
//     };
//     let second = loop {
//         i = match i.checked_sub(1) {
//             Some(i) => i,
//             None => {
//                 return false;
//             }
//         };
//         if map[i][first.1 + 1] == '#' {
//             break (i, first.1 + 1);
//         }
//     };
//     let third = {
//         if second.0 == map.len() - 1 || loc.1 == map[0].len() - 1 {
//             return false;
//         }
//         (second.0 + 1, loc.1 + 1)
//     };

//     map[third.0][third.1] == '#'
// }

// fn find_rectangle_for_left(map: &Vec<Vec<char>>, loc: &(usize, usize)) -> bool {
//     let print = (8, 1) == *loc;
//     if print {
//         println!("finding rectangle for left dir with obstacle at {:?}", loc);
//     }

//     let (mut i, mut j) = *loc;
//     j += 1;
//     let first = loop {
//         i = match i.checked_sub(1) {
//             Some(i) => i,
//             None => {
//                 return false;
//             }
//         };
//         if map[i][j] == '#' {
//             break (i, j);
//         }
//     };
//     if print {
//         println!("Found first location at {:?}", first);
//     }
//     let second = loop {
//         j += 1;
//         if j >= map.len() {
//             return false;
//         }
//         if map[first.0 + 1][j] == '#' {
//             break (first.0 + 1, j);
//         }
//     };
//     if print {
//         println!("Found second location at {:?}", second);
//     }
//     let third = {
//         if loc.0 == map.len() - 1 || second.1 == 0 {
//             return false;
//         }
//         (loc.0 + 1, second.1 - 1)
//     };
//     if print {
//         println!("Found third location at {:?}", third);
//     }

//     map[third.0][third.1] == '#'
// }

fn find_current_loc(map: &Vec<Vec<char>>) -> Option<(usize, usize)> {
    for i in 0..map.len() {
        for j in 0..map[0].len() {
            if ['^', '>', 'v', '<'].contains(&map[i][j]) {
                return Some((i, j));
            }
        }
    }
    return None;
}

fn get_movement(c: &char) -> (isize, isize) {
    match c {
        '^' => (-1, 0),
        '>' => (0, 1),
        'v' => (1, 0),
        '<' => (0, -1),
        _ => panic!("Unexpected direction for location"),
    }
}

fn make_turn(c: &char) -> char {
    match c {
        '^' => '>',
        '>' => 'v',
        'v' => '<',
        '<' => '^',
        _ => panic!("Unexpected direction for location"),
    }
}

fn is_on_map(map: &Vec<Vec<char>>, loc: &(isize, isize)) -> bool {
    loc.0 >= 0
        && loc.0 < map.len().try_into().unwrap()
        && loc.1 >= 0
        && loc.1 < map[0].len().try_into().unwrap()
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

fn print_map(map: &Vec<Vec<char>>) {
    println!("--------------------------");
    // println!("{}", map[0].iter().collect::<String>());
    println!(
        "{}",
        map.iter()
            .map(|line| line.iter().collect::<String>())
            .collect::<Vec<String>>()
            .join("\n")
    );
    println!("--------------------------");
}
