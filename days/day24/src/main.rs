use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::time::Instant;

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let (equations, lookup, max_z) = read_input();

    let start = Instant::now();
    println!(
        "Result for part 1: {:?}",
        part_1(&equations, &lookup, max_z)
    );
    println!("Elapsed time: {:?}", start.elapsed());

    let start = Instant::now();
    println!(
        "Result for part 2: {:?}",
        part_2(&equations, &lookup, max_z)
    );
    println!("Elapsed time: {:?}", start.elapsed());
}

fn part_1(
    equations: &HashMap<String, Equation>,
    lookup: &HashMap<String, bool>,
    max_z: u32,
) -> usize {
    let mut lookup = lookup.clone();
    let mut result = 0_usize;
    for i in (0..=max_z) {
        let z = match equations.get(&format!("z{:02}", i)) {
            Some(eq) => eq.val(equations, &mut lookup),
            None => false,
        };
        let z = if z { 1_usize } else { 0_usize };
        result += z * 2_usize.pow(i);
    }

    result
}

fn part_2(
    equations: &HashMap<String, Equation>,
    lookup: &HashMap<String, bool>,
    max_z: u32,
) -> String {
    let mut lookup = lookup.clone();
    for i in (0..=max_z) {
        let z = match equations.get(&format!("z{:02}", i)) {
            Some(eq) => eq.val(equations, &mut lookup),
            None => false,
        };
        let &x = lookup.get(&format!("x{:02}", i)).unwrap_or(&false);
        let &y = lookup.get(&format!("y{:02}", i)).unwrap_or(&false);

        let mut deps = HashSet::<String>::new();
        if let Some(eq) = equations.get(&format!("z{:02}", i)) {
            eq.dependencies(equations, &mut deps);
        }
        println!("z{:02} has {} dependencies", i, deps.len());
        println!(
            "{}",
            format!("z{:02}: expected={}, actual={}", i, x && y, z)
        );
        if (x && y) != z {
            println!("MISMATCH!");
        }
    }
    for i in (0..=max_z) {}

    "".to_string()
}

enum Operator {
    And,
    Or,
    Xor,
}

impl Operator {
    fn from(op: &str) -> Self {
        match op {
            "AND" => Self::And,
            "OR" => Self::Or,
            "XOR" => Self::Xor,
            _ => panic!("Unknown string"),
        }
    }

    fn apply(&self, lhs: bool, rhs: bool) -> bool {
        match self {
            Operator::And => lhs & rhs,
            Operator::Or => lhs | rhs,
            Operator::Xor => lhs ^ rhs,
        }
    }
}

struct Equation {
    lhs: String,
    rhs: String,
    val: String,
    op: Operator,
}

impl Equation {
    fn new(lhs: &str, op: &str, rhs: &str, val: &str) -> Self {
        Self {
            lhs: lhs.to_string(),
            op: Operator::from(op),
            rhs: rhs.to_string(),
            val: val.to_string(),
        }
    }

    fn val(
        &self,
        equations: &HashMap<String, Equation>,
        lookup: &mut HashMap<String, bool>,
    ) -> bool {
        if let Some(&val) = lookup.get(&self.val) {
            val
        } else {
            let lhs_val = {
                if let Some(lhs) = lookup.get(&self.lhs) {
                    *lhs
                } else {
                    equations.get(&self.lhs).unwrap().val(equations, lookup)
                }
            };
            let rhs_val = {
                if let Some(rhs) = lookup.get(&self.rhs) {
                    *rhs
                } else {
                    equations.get(&self.rhs).unwrap().val(equations, lookup)
                }
            };
            let val = self.op.apply(lhs_val, rhs_val);
            lookup.insert(self.val.clone(), val);
            val
        }
    }

    fn dependencies(&self, equations: &HashMap<String, Equation>, deps: &mut HashSet<String>) {
        if !self.lhs.starts_with("x") && !self.lhs.starts_with("y") {
            deps.insert(self.lhs.clone());
        }
        if !self.rhs.starts_with("x") && !self.rhs.starts_with("y") {
            deps.insert(self.rhs.clone());
        }
        if let Some(lhs_eq) = equations.get(&self.lhs) {
            lhs_eq.dependencies(equations, deps);
        }
        if let Some(rhs_eq) = equations.get(&self.rhs) {
            rhs_eq.dependencies(equations, deps);
        }
    }
}

fn read_input() -> (HashMap<String, Equation>, HashMap<String, bool>, u32) {
    let re = Regex::new(r"(?<lhs>\w{3}) (?<op>\w{2,3}) (?<rhs>\w{3}) -> (?<val>\w{3})\n").unwrap();

    let (lookup, equations) = INPUT.split_once("\n\n").unwrap();
    let mut lookup = lookup
        .lines()
        .flat_map(|l| l.split_once(": "))
        .map(|(name, val)| {
            (
                name.to_string(),
                match val {
                    "1" => true,
                    "0" => false,
                    _ => panic!("Either 1 or 0"),
                },
            )
        })
        .collect::<HashMap<String, bool>>();

    let mut max_z = u32::MIN;
    let equations = re
        .captures_iter(equations)
        .map(|capture| {
            let lhs = &capture["lhs"];
            let op = &capture["op"];
            let rhs = &capture["rhs"];
            let val = &capture["val"];

            for var in [lhs, rhs, val] {
                if var.starts_with('z') {
                    let z = var[1..].parse::<u32>().unwrap();
                    if z > max_z {
                        max_z = z;
                    }
                }
            }

            (val.to_string(), Equation::new(lhs, op, rhs, val))
        })
        .collect::<HashMap<String, Equation>>();

    (equations, lookup, max_z)
}
