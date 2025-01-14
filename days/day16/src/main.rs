use std::collections::{BinaryHeap, HashSet};
use std::fs::read_to_string;
use std::time::Instant;

const INPUT: &str = "./days/day16/example.txt";

fn main() {
    let start = Instant::now();
    println!("Result for part 1: {}", part_1());
    println!("Elapsed time: {:?}", start.elapsed());

    // let start = Instant::now();
    // println!("Result for part 2: {}", part_2());
    // println!("Elapsed time: {:?}", start.elapsed());
}

fn part_1() -> usize {
    let (map, start, end) = &mut read_input();
    dijkstra(map, &start, &end)
}

fn dijkstra(
    map: &mut Vec<Vec<Option<Node>>>,
    start: &(usize, usize),
    end: &(usize, usize),
) -> usize {
    let mut candidates = map
        .iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.iter()
                .enumerate()
                .filter_map(|(j, cell)| if cell.is_some() { Some((i, j)) } else { None })
                .collect::<HashSet<_>>()
        })
        .collect::<HashSet<_>>();

    while !candidates.is_empty() {
        let loc = brute_force_min_heap(&map, &candidates);
        let vertex = match map[loc.0][loc.1] {
            Some(v) => v,
            None => panic!("Should never get into a non-valid location"),
        };
        candidates.remove(&loc);

        // println!(
        //     "Examining {:?} with cost and movement: ({:?}, {:?})",
        //     loc, vertex.cost, vertex.last_move
        // );

        if loc == *end {
            return vertex.cost;
        }

        for ((i, j), movement) in [
            ((loc.0 - 1, loc.1), Movement::UP),
            ((loc.0 + 1, loc.1), Movement::DOWN),
            ((loc.0, loc.1 - 1), Movement::LEFT),
            ((loc.0, loc.1 + 1), Movement::RIGHT),
        ] {
            if let Some(neighbor) = map
                .get_mut(i)
                .and_then(|row| row.get_mut(j))
                .and_then(|o| o.as_mut())
            {
                let cost = if movement == vertex.last_move.unwrap() {
                    vertex.cost + 1
                } else {
                    vertex.cost + 1001
                };

                if neighbor.cost > cost {
                    neighbor.cost = cost;
                    neighbor.last_move = Some(movement);
                }
            }
        }
    }

    panic!("Can't find the destination!");
}

fn brute_force_min_heap(
    map: &Vec<Vec<Option<Node>>>,
    candidates: &HashSet<(usize, usize)>,
) -> (usize, usize) {
    let mut current_min = usize::MAX;
    let mut loc = None::<(usize, usize)>;
    for i in 0..map.len() {
        for j in 0..map[0].len() {
            if let Some(node) = &map[i][j] {
                if current_min > node.cost && candidates.contains(&(i, j)) {
                    current_min = node.cost;
                    loc = Some((i, j));
                }
            };
        }
    }
    match loc {
        Some(l) => l,
        None => panic!("Can't find a min"),
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Movement {
    UP,
    DOWN,
    LEFT,
    RIGHT,
    CLOCK,
    COUNTERCLOCK,
}

impl Movement {
    fn to_char(&self) -> Option<char> {
        match self {
            Movement::UP => Some('^'),
            Movement::DOWN => Some('v'),
            Movement::LEFT => Some('<'),
            Movement::RIGHT => Some('>'),
            _ => None,
        }
    }
}

#[derive(Debug, Copy, Clone)]
struct Node {
    last_move: Option<Movement>,
    cost: usize,
}

fn read_input() -> (Vec<Vec<Option<Node>>>, (usize, usize), (usize, usize)) {
    let mut start = None::<(usize, usize)>;
    let mut end = None::<(usize, usize)>;

    let str = read_to_string(INPUT).unwrap();
    let map = str
        .lines()
        .enumerate()
        .map(|(i, l)| {
            l.chars()
                .enumerate()
                .map(|(j, c)| match c {
                    '#' => None,
                    '.' => Some(Node {
                        last_move: None,
                        cost: usize::MAX,
                    }),
                    'S' => {
                        start = Some((i, j));
                        Some(Node {
                            last_move: Some(Movement::RIGHT),
                            cost: 0,
                        })
                    }
                    'E' => {
                        end = Some((i, j));
                        Some(Node {
                            last_move: None,
                            cost: usize::MAX,
                        })
                    }
                    _ => panic!("Unknown char"),
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    match start.zip(end) {
        Some((start, end)) => (map, start, end),
        None => panic!("Where did start and end go?"),
    }
}

// *******************************************

// fn dijkstra(map: &mut Vec<Vec<Cell>>, start: &(usize, usize), end: &(usize, usize)) -> usize {
//     let mut frontier = BinaryHeap::<Cell>::new();
//     let start_cell = Rc::clone(&map[start.0][start.1]);
//     frontier.push(start_cell);

//     loop {
//         let cell = match frontier.pop() {
//             Some(c) => c,
//             None => panic!("Unable to find destination"),
//         };

//         let mut node = cell.borrow_mut();
//         if let Some(ref mut node) = *node {
//             if node.loc == *end {
//                 return node.cost.unwrap();
//             }

//             let (i, j) = node.loc;
//             node.has_expanded = true;
//             let neighbors = [
//                 (map.get(i - 1).and_then(|row| row.get(j)), Movement::UP),
//                 (map.get(i + 1).and_then(|row| row.get(j)), Movement::DOWN),
//                 (map.get(i).and_then(|row| row.get(j - 1)), Movement::LEFT),
//                 (map.get(i).and_then(|row| row.get(j + 1)), Movement::RIGHT),
//             ]
//             .into_iter()
//             .filter(|(n, m)| n.is_some())
//             .map(|(n, m)| (n.unwrap(), m));

//             for (neighbor, movement) in neighbors {
//                 let neighbor_ref = neighbor.borrow();
//                 let neighbor_node = neighbor_ref.as_ref().unwrap();

//                 let in_frontier = frontier.iter().cloned().any(|f| {
//                     f.borrow()
//                         .as_ref()
//                         .map_or(false, |n| n.loc == neighbor_node.loc)
//                 });

//                 if !neighbor_node.has_expanded && !in_frontier {
//                     frontier.push(Rc::clone(neighbor));
//                 }
//             }
//         }
//     }

//     0
// }

// #[derive(Debug, Clone, Eq, PartialEq, Copy)]
// enum Movement {
//     UP,
//     DOWN,
//     LEFT,
//     RIGHT,
//     CLOCK,
//     COUNTERCLOCK,
// }

// impl Movement {
//     fn to_char(&self) -> Option<char> {
//         match self {
//             Movement::UP => Some('^'),
//             Movement::DOWN => Some('v'),
//             Movement::LEFT => Some('<'),
//             Movement::RIGHT => Some('>'),
//             _ => None,
//         }
//     }
// }

// #[derive(Debug)]
// struct Node {
//     loc: (usize, usize),
//     has_expanded: bool,
//     prev_move: Option<Movement>,
//     cost: Option<usize>,
// }

// impl Node {
//     fn new(loc: (usize, usize)) -> Self {
//         Self {
//             loc,
//             has_expanded: false,
//             prev_move: None,
//             cost: None,
//         }
//     }
// }

// impl Ord for Node {
//     fn cmp(&self, other: &Self) -> Ordering {
//         // REVERSED FOR MIN HEAP!
//         other.cost.cmp(&self.cost)
//     }
// }

// impl PartialOrd for Node {
//     fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
//         // REVERSED FOR MIN HEAP!
//         other.cost.partial_cmp(&self.cost)
//     }
// }

// impl Eq for Node {}

// impl PartialEq for Node {
//     fn eq(&self, other: &Self) -> bool {
//         self.cost.eq(&other.cost)
//     }
// }

// type Cell = Rc<RefCell<Option<Node>>>;

// fn dijkstra(map: &Vec<Vec<char>>, start: (usize, usize)) -> Path {
//     let mut paths = BinaryHeap::<Path>::new();

//     let mut all_possibles = BinaryHeap::<Path>::new();

//     let mut init = Path::new();
//     init.push(Step {
//         loc: start,
//         movement: Movement::RIGHT,
//     });
//     paths.push(init);

//     while !paths.is_empty() {
//         let path = paths.pop().unwrap();
//         let step = path.vertex().unwrap();
//         let vertex = step.loc;

//         let next_steps = step.neighbors().into_iter().filter(|s| {
//             (0..map.len()).contains(&s.loc.0)
//                 && (0..map[0].len()).contains(&s.loc.1)
//                 && map[s.loc.0][s.loc.1] != '#'
//                 && !path.contains(s)
//         });

//         for next_step in next_steps {
//             if map[next_step.loc.0][next_step.loc.1] == 'E' {
//                 // dbg!(&path);
//                 return path;
//                 // all_possibles.push(path.clone());
//             }

//             let mut p = path.clone();
//             p.push(next_step);
//             paths.push(p);
//         }
//     }
//     // println!("Found {} paths!!!", all_possibles.len());
//     // all_possibles.pop().unwrap()
//     panic!("Somehow never found the exit");
// }

// #[derive(Debug, Clone, Eq, PartialEq, Copy)]
// enum Movement {
//     UP,
//     DOWN,
//     LEFT,
//     RIGHT,
//     CLOCK,
//     COUNTERCLOCK,
// }

// impl Movement {
//     fn to_char(&self) -> Option<char> {
//         match self {
//             Movement::UP => Some('^'),
//             Movement::DOWN => Some('v'),
//             Movement::LEFT => Some('<'),
//             Movement::RIGHT => Some('>'),
//             _ => None,
//         }
//     }
// }

// #[derive(Debug, Clone)]
// struct Step {
//     loc: (usize, usize),
//     movement: Movement,
// }

// impl Step {
//     fn neighbors(&self) -> [Self; 4] {
//         [
//             Self {
//                 loc: (self.loc.0 - 1, self.loc.1),
//                 movement: Movement::UP,
//             },
//             Self {
//                 loc: (self.loc.0 + 1, self.loc.1),
//                 movement: Movement::DOWN,
//             },
//             Self {
//                 loc: (self.loc.0, self.loc.1 - 1),
//                 movement: Movement::LEFT,
//             },
//             Self {
//                 loc: (self.loc.0, self.loc.1 + 1),
//                 movement: Movement::RIGHT,
//             },
//         ]
//     }
// }

// #[derive(Debug, Clone)]
// struct Path {
// derive
//     steps: Vec<Step>,
//     cost: usize,
// }

// impl Path {
//     fn new() -> Self {
//         Self {
//             steps: Vec::<Step>::new(),
//             cost: 0,
//         }
//     }

//     fn contains(&self, step: &Step) -> bool {
//         self.steps.iter().find(|s| s.loc == step.loc).is_some()
//     }

//     fn push(&mut self, next_step: Step) {
//         if !self.steps.is_empty() {
//             let step = self.steps.last().unwrap();
//             match (step.movement, next_step.movement) {
//                 (Movement::UP, Movement::RIGHT)
//                 | (Movement::RIGHT, Movement::DOWN)
//                 | (Movement::DOWN, Movement::LEFT)
//                 | (Movement::LEFT, Movement::UP) => {
//                     self.cost += 1000;
//                     self.steps.push(Step {
//                         loc: step.loc,
//                         movement: Movement::CLOCK,
//                     })
//                 }
//                 (Movement::UP, Movement::LEFT)
//                 | (Movement::LEFT, Movement::DOWN)
//                 | (Movement::DOWN, Movement::RIGHT)
//                 | (Movement::RIGHT, Movement::UP) => {
//                     self.cost += 1000;
//                     self.steps.push(Step {
//                         loc: step.loc,
//                         movement: Movement::COUNTERCLOCK,
//                     })
//                 }
//                 (step_movement, next_step_movement) => {
//                     if step_movement != next_step_movement {
//                         panic!(
//                             "This would be an impossible move: {:?} to {:?}",
//                             step_movement, next_step_movement
//                         );
//                     }
//                 }
//             }
//         }

//         self.cost += 1;
//         self.steps.push(next_step);
//     }

//     fn vertex(&self) -> Option<&Step> {
//         self.steps.last()
//     }
// }

// impl Ord for Path {
//     fn cmp(&self, other: &Self) -> Ordering {
//         // REVERSED FOR MIN HEAP!
//         other.cost.cmp(&self.cost)
//     }
// }

// impl PartialOrd for Path {
//     fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
//         // REVERSED FOR MIN HEAP!
//         other.cost.partial_cmp(&self.cost)
//     }
// }

// impl Eq for Path {}

// impl PartialEq for Path {
//     fn eq(&self, other: &Self) -> bool {
//         self.cost.eq(&other.cost)
//     }
// }

// fn print_map(map: &Vec<Vec<char>>, path: &Path) {
//     let mut map_with_path = map.clone();
//     for step in path.steps.iter() {
//         match step.movement.to_char() {
//             Some(c) => map_with_path[step.loc.0][step.loc.1] = c,
//             None => (),
//         }
//     }
//     let str = map_with_path
//         .iter()
//         .map(|row| row.iter().collect::<String>())
//         .collect::<Vec<_>>()
//         .join("\n");
//     println!("{}", str);
// }

// fn read_input() -> (Vec<Vec<Node>>, (usize, usize), (usize, usize)) {
//     let mut start = None::<(usize, usize)>;
//     let mut end = None::<(usize, usize)>;

//     let str = read_to_string(INPUT).unwrap();
//     let map = str
//         .lines()
//         .enumerate()
//         .map(|(i, l)| {
//             l.chars()
//                 .enumerate()
//                 .map(|(j, c)| match c {
//                     '#' => Rc::new(RefCell::new(None)),
//                     '.' => Rc::new(RefCell::new(Some(Node::new((i, j))))),
//                     'S' => {
//                         start = Some((i, j));
//                         Rc::new(RefCell::new(Some(Node {
//                             loc: (i, j),
//                             has_expanded: false,
//                             prev_move: Some(Movement::RIGHT),
//                             cost: Some(0),
//                         })))
//                     }
//                     'E' => {
//                         end = Some((i, j));
//                         Rc::new(RefCell::new(Some(Node::new((i, j)))))
//                     }
//                     _ => panic!("Unknown char"),
//                 })
//                 .collect::<Vec<_>>()
//         })
//         .collect::<Vec<_>>();

//     match start.zip(end) {
//         Some((start, end)) => (map, start, end),
//         None => panic!("Where did start go?"),
//     }
// }
