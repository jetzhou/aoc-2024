use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fmt;
use std::fs::read_to_string;
use std::hash::{Hash, Hasher};
use std::time::Instant;

const INPUT: &str = "./days/day12/input.txt";

fn main() {
    let mut garden = read_input();
    let mut sorted = HashMap::<char, HashSet<Location>>::new();
    let max_i = garden.len();
    let max_j = garden[0].len();

    for i in 0..max_i {
        for j in 0..max_j {
            let c = garden[i][j];
            sorted
                .entry(c)
                .or_insert(HashSet::<Location>::new())
                .insert(Location::from(i, j, max_i, max_j).expect("Always valid values"));
        }
    }

    let mut regions = Vec::<Node>::new();
    for (c, locations) in sorted.iter() {
        regions.extend(search_regions(&locations));
    }

    let start = Instant::now();
    println!("Result for part 1: {}", part1(&regions));
    println!("Elapsed time: {:?}", start.elapsed());

    let mut garden = read_input();
    let start = Instant::now();
    println!("Result for part 2: {}", part2(&regions));
    println!("Elapsed time: {:?}", start.elapsed());
}

fn part1(regions: &Vec<Node>) -> usize {
    regions.iter().map(|n| n.area() * n.perimeter()).sum()
}

fn part2(regions: &Vec<Node>) -> usize {
    regions.iter().map(|n| n.area() * n.bulk_perimeter()).sum()
    // let mut price = 0;
    // for node in regions {
    //     println!(
    //         "For area={}, bulk_periemeter={} ",
    //         node.area(),
    //         node.bulk_perimeter()
    //     );
    // }

    // price
}

fn search_regions(locations: &HashSet<Location>) -> Vec<Node> {
    let mut nodes = Vec::<Node>::new();

    let mut locations = locations.clone();
    while !locations.is_empty() {
        let mut node = Node::new(
            *locations
                .iter()
                .next()
                .expect("len is always greater than 0"),
        );

        let mut covered = HashSet::<Location>::new();
        search(&mut node, &mut covered, &locations);

        locations.retain(|l| !covered.contains(l));
        nodes.push(node);
    }

    nodes
}

fn search(node: &mut Node, visited: &mut HashSet<Location>, availables: &HashSet<Location>) {
    visited.insert(node.loc);

    let neighbor_locs = node.loc.get_neighbors();

    let mut children = Vec::<Node>::new();
    for neighbor_loc in neighbor_locs {
        if availables.contains(&neighbor_loc) {
            node.add_neighbor(neighbor_loc);

            if !visited.contains(&neighbor_loc) {
                let mut neighbor = Node::new(neighbor_loc);
                search(&mut neighbor, visited, availables);
                children.push(neighbor);
            }
        }
    }

    for child in children {
        node.add_child(child);
    }
}

fn read_input() -> Vec<Vec<char>> {
    let str = match read_to_string(INPUT) {
        Ok(s) => s,
        Err(e) => panic!("Can't read input file"),
    };
    str.lines().map(|l| l.chars().collect()).collect()
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
enum Orientation {
    Horizontal,
    Vertical,
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
struct Edge {
    i: usize,
    j: usize,
    orientation: Orientation,
}

#[derive(Debug, Eq, Clone, Hash)]
struct Node {
    loc: Location,
    neighbors: Vec<Location>,
    children: Vec<Box<Node>>,
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.loc == other.loc
    }
}

impl Node {
    fn new(loc: Location) -> Self {
        Self {
            loc,
            neighbors: Vec::new(),
            children: Vec::new(),
        }
    }

    fn add_neighbor(&mut self, neighbor_loc: Location) {
        self.neighbors.push(neighbor_loc);
    }

    fn add_child(&mut self, child: Node) {
        self.children.push(Box::new(child));
    }

    fn area(&self) -> usize {
        1 + self.children.iter().map(|n| n.area()).sum::<usize>()
    }

    fn perimeter(&self) -> usize {
        (4 as usize)
            .checked_sub(self.neighbors.len())
            .expect("can't overflow")
            .checked_add(self.children.iter().map(|n| n.perimeter()).sum())
            .expect("can't overflow")
    }

    fn bulk_perimeter(&self) -> usize {
        let mut sorted_coordinates = HashMap::<(Orientation, usize), BinaryHeap<usize>>::new();
        let edges = self.outside_edges();
        for edge in edges {
            let (index, coordinate) = match edge.orientation {
                Orientation::Vertical => (edge.j, edge.i),
                Orientation::Horizontal => (edge.i, edge.j),
            };
            sorted_coordinates
                .entry((edge.orientation, index))
                .or_insert(BinaryHeap::<usize>::new())
                .push(coordinate);
        }

        let mut bulk_perimeter = 0;
        for coordinates in sorted_coordinates.into_values() {
            let gaps = coordinates
                .into_sorted_vec()
                .windows(2)
                .map(|adjacents| match adjacents[1] - adjacents[0] {
                    1 => 0,
                    _ => 1,
                })
                .sum::<usize>();
            bulk_perimeter += gaps + 1;
        }

        bulk_perimeter
    }

    fn outside_edges(&self) -> HashSet<Edge> {
        let mut edges = HashSet::<Edge>::new();
        let mut possibles = [
            // left
            Some(Edge {
                i: self.loc.i,
                j: self.loc.j,
                orientation: Orientation::Vertical,
            }),
            // right
            Some(Edge {
                i: self.loc.i,
                j: self.loc.j + 1,
                orientation: Orientation::Vertical,
            }),
            // up
            Some(Edge {
                i: self.loc.i,
                j: self.loc.j,
                orientation: Orientation::Horizontal,
            }),
            // down
            Some(Edge {
                i: self.loc.i + 1,
                j: self.loc.j,
                orientation: Orientation::Horizontal,
            }),
        ];
        for neighbor in &self.neighbors {
            if self.loc.i == neighbor.i {
                // left
                if self.loc.j == neighbor.j + 1 {
                    possibles[0] = None;
                // right
                } else if self.loc.j + 1 == neighbor.j {
                    possibles[1] = None;
                }
            } else if self.loc.j == neighbor.j {
                // up
                if self.loc.i == neighbor.i + 1 {
                    possibles[2] = None;
                // down
                } else if self.loc.i + 1 == neighbor.i {
                    possibles[3] = None;
                }
            }
        }
        edges.extend(possibles.into_iter().flatten());

        for child in &self.children {
            edges.extend(child.outside_edges());
        }

        edges
    }
}

#[derive(Debug, Eq, PartialEq, Clone, Copy, Hash)]
struct Location {
    i: usize,
    j: usize,
    max_i: usize,
    max_j: usize,
}

impl Location {
    fn from(i: usize, j: usize, max_i: usize, max_j: usize) -> Option<Self> {
        if i < max_i && j < max_j {
            Some(Self { i, j, max_i, max_j })
        } else {
            None
        }
    }

    fn from_option(i: Option<usize>, j: Option<usize>, max_i: usize, max_j: usize) -> Option<Self> {
        match (i, j) {
            (Some(i), Some(j)) => Self::from(i, j, max_i, max_j),
            _ => None,
        }
    }

    fn get_neighbors(&self) -> HashSet<Location> {
        [
            Location::from_option(self.i.checked_sub(1), Some(self.j), self.max_i, self.max_j),
            Location::from_option(self.i.checked_add(1), Some(self.j), self.max_i, self.max_j),
            Location::from_option(Some(self.i), self.j.checked_sub(1), self.max_i, self.max_j),
            Location::from_option(Some(self.i), self.j.checked_add(1), self.max_i, self.max_j),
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
