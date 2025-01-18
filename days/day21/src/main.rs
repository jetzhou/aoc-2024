use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::iter::once;
use std::time::Instant;

const INPUT: &str = include_str!("../example.txt");

const N: char = '^';
const E: char = '>';
const S: char = 'v';
const W: char = '<';

fn main() {
    let start = Instant::now();
    println!("Result for part 1: {}", part_1());
    println!("Elapsed time: {:?}", start.elapsed());

    // let start = Instant::now();
    // println!("Result for part 2: {}", part_2());
    // println!("Elapsed time: {:?}", start.elapsed());
}

fn part_1() -> usize {
    // let dir_pad = init_dir_pad();
    // let num_pad = init_num_pad();
    let goal = "02";

    let expanded = once('A')
        .chain(goal.chars())
        .collect::<Vec<_>>()
        .windows(2)
        .map(|pair| shortest_movements(pair[0], pair[1]))
        .collect::<String>();

    dbg!(expanded);

    // let path = dijkstra('2', '9', get_num_pad_neighbors);
    // dbg!(translate_num_to_dir(path, 2));

    0
}

fn part_2() -> usize {
    0
}

fn translate_num_to_dir(path: String, times: usize) -> String {
    let mut expanded = path;
    for i in (0..times) {
        expanded = once('A')
            .chain(expanded.chars())
            .collect::<Vec<_>>()
            .windows(2)
            .map(|pair| format!("{}{}", expand_movement(pair[0], pair[1]), 'A'))
            .collect::<String>();
    }
    expanded
}

// fn dijkstra<F>(start: char, end: char, neighbor_fn: F) -> String
// where
//     F: Fn(char) -> Vec<(char, char)>,
// {
//     let mut expanded = HashSet::<char>::new();
//     let mut frontier = Frontier::new();
//     frontier.upsert(start, "".to_string());

//     while let Some((curr, path)) = frontier.pop() {
//         if curr == end {
//             return path;
//         }

//         expanded.insert(curr);

//         for (neighbor, movement) in neighbor_fn(curr) {
//             if !expanded.contains(&neighbor) {
//                 let new_path = format!("{}{}", path, movement);
//                 if !frontier.contains_key(&neighbor)
//                     || frontier
//                         .get(&neighbor)
//                         .is_some_and(|old_path| old_path.len() > new_path.len())
//                 {
//                     frontier.upsert(neighbor, new_path);
//                 }
//             }
//         }
//     }

//     panic!("Did not find the end goal!");
// }

fn shortest_movements(from: char, to: char) -> String {
    let paths = shortest_paths(from, to);
    paths
        .iter()
        .map(|path| translate_num_to_dir(path.clone(), 2))
        .min_by(|p1, p2| p1.len().cmp(&p2.len()))
        .expect("Should have at least one path")
}

fn shortest_paths(start: char, end: char) -> Vec<String> {
    let mut paths_map = HashMap::<char, Vec<String>>::new();
    paths_map.insert(start, vec!["".to_string()]);

    let mut expanded = HashSet::<char>::new();
    let mut queue = VecDeque::<char>::new();
    queue.push_back(start);

    while let Some(curr) = queue.pop_front() {
        if curr == end {
            return paths_map
                .get(&end)
                .cloned()
                .expect("Should have found paths to end node");
        }

        if expanded.contains(&curr) {
            continue;
        }

        let current_paths = paths_map.get(&curr).unwrap().clone();
        for (neighbor, movement) in get_num_pad_neighbors(curr) {
            let mut new_paths = current_paths
                .iter()
                .map(|p| format!("{}{}", p, movement))
                .collect::<Vec<_>>();

            paths_map
                .entry(neighbor)
                .or_insert_with(Vec::new)
                .extend(new_paths);
            if !expanded.contains(&neighbor) {
                queue.push_back(neighbor);
            }
        }
        expanded.insert(curr);
    }

    panic!("Did not find the end goal!");
}

struct Frontier {
    priority: BinaryHeap<Vertex>,
    vertices: HashMap<char, String>,
}

impl Frontier {
    fn new() -> Self {
        Self {
            priority: BinaryHeap::<Vertex>::new(),
            vertices: HashMap::<char, String>::new(),
        }
    }

    fn contains_key(&self, key: &char) -> bool {
        self.vertices.contains_key(key)
    }

    fn get(&self, key: &char) -> Option<&String> {
        self.vertices.get(key)
    }

    fn pop(&mut self) -> Option<(char, String)> {
        if let Some(Vertex { path, key }) = self.priority.pop() {
            self.vertices.remove_entry(&key)
        } else {
            None
        }
    }

    fn upsert(&mut self, key: char, path: String) -> Option<String> {
        self.priority.retain(|v| v.key != key);
        self.priority.push(Vertex {
            path: path.clone(),
            key,
        });

        self.vertices.insert(key, path)
    }
}

#[derive(Eq, PartialEq)]
struct Vertex {
    path: String,
    key: char,
}

impl Ord for Vertex {
    fn cmp(&self, other: &Self) -> Ordering {
        // reverse ordering for min heap
        other.path.len().cmp(&self.path.len())
    }
}

impl PartialOrd for Vertex {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        // reverse ordering for min heap
        other.path.len().partial_cmp(&self.path.len())
    }
}

fn get_num_pad_neighbors(key: char) -> Vec<(char, char)> {
    match key {
        'A' => vec![('3', N), ('0', W)],
        '0' => vec![('2', N), ('A', E)],
        '1' => vec![('4', N), ('2', E)],
        '2' => vec![('5', N), ('3', E), ('0', S), ('1', W)],
        '3' => vec![('6', N), ('A', S), ('2', W)],
        '4' => vec![('7', N), ('5', E), ('1', S)],
        '5' => vec![('8', N), ('6', E), ('2', S), ('4', W)],
        '6' => vec![('9', N), ('3', S), ('5', W)],
        '7' => vec![('8', E), ('4', S)],
        '8' => vec![('9', E), ('5', S), ('7', W)],
        '9' => vec![('6', S), ('8', W)],
        _ => panic!("Unknown number key: {}", key),
    }
}

fn get_dir_pad_neighbors(key: char) -> Vec<(char, char)> {
    match key {
        'A' => vec![('>', S), ('^', W)],
        '^' => vec![('A', E), ('v', S)],
        '>' => vec![('A', N), ('v', W)],
        'v' => vec![('^', N), ('>', E), ('<', W)],
        '<' => vec![('v', E)],
        _ => panic!("Unknown direction key: {}", key),
    }
}

fn expand_movement(from: char, to: char) -> String {
    match format!("{}{}", from, to).as_str() {
        "^^" | ">>" | "vv" | "<<" | "AA" => "".to_string(),
        "v^" | ">A" => [N].iter().collect(),
        "^v" | "A>" => [S].iter().collect(),
        "<v" | "v>" | "^A" => [E].iter().collect(),
        "v<" | ">v" | "A^" => [W].iter().collect(),
        "vA" | "<^" => [E, N].iter().collect(),
        "Av" | "^<" => [S, W].iter().collect(),
        "><" => [W, W].iter().collect(),
        "<>" => [E, E].iter().collect(),
        "^>" => [E, S].iter().collect(),
        ">^" => [N, W].iter().collect(),
        "<A" => [E, E, N].iter().collect(),
        "A<" => [S, W, W].iter().collect(),
        _ => panic!("Unknown movement combos: (\"{from}\", \"{to}\")"),
    }
}
