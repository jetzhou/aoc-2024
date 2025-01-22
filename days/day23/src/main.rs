use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let network = read_input();

    let start = Instant::now();
    println!("Result for part 1: {:?}", part_1(&network));
    println!("Elapsed time: {:?}", start.elapsed());

    let start = Instant::now();
    println!("Result for part 2: {:?}", part_2(&network));
    println!("Elapsed time: {:?}", start.elapsed());
}

fn part_1(network: &HashMap<String, HashSet<String>>) -> usize {
    network
        .iter()
        .flat_map(|(&ref comp, &ref connected)| {
            let mut inner = HashSet::<String>::new();
            let iter = connected.iter().collect::<Vec<_>>();
            for i in (0..iter.len() - 1) {
                for j in (i + 1..iter.len()) {
                    let neighbor1 = iter[i];
                    let neighbor2 = iter[j];

                    if !comp.starts_with('t')
                        && !neighbor1.starts_with('t')
                        && !neighbor2.starts_with('t')
                    {
                        continue;
                    }

                    if network
                        .get(neighbor1)
                        .is_some_and(|c| c.contains(neighbor2))
                        || network
                            .get(neighbor2)
                            .is_some_and(|c| c.contains(neighbor1))
                    {
                        let mut triplet = [comp, neighbor1, neighbor2];
                        triplet.sort();
                        inner.insert(format!("{},{},{}", triplet[0], triplet[1], triplet[2]));
                    }
                }
            }
            inner
        })
        .collect::<HashSet<_>>()
        .len()
}

fn part_2(network: &HashMap<String, HashSet<String>>) -> String {
    // Initialize R, P, X
    let r: HashSet<String> = HashSet::new();
    let mut p: HashSet<String> = network.keys().cloned().collect();
    let mut x: HashSet<String> = HashSet::new();

    // Collect cliques
    let mut cliques: Vec<Vec<String>> = Vec::new();
    bron_kerbosch_v2(&r, &mut p, &mut x, network, &mut cliques);

    cliques
        .iter()
        .max_by_key(|c| c.len())
        .expect("At least one result")
        .join(",")
}

fn bron_kerbosch_v2(
    r: &HashSet<String>,
    p: &mut HashSet<String>,
    x: &mut HashSet<String>,
    g: &HashMap<String, HashSet<String>>,
    cliques: &mut Vec<Vec<String>>,
) {
    if p.is_empty() && x.is_empty() {
        if r.len() > 2 {
            let mut clique: Vec<String> = r.iter().cloned().collect();
            clique.sort();
            cliques.push(clique);
        }
        return;
    }

    // Choose a pivot with the maximum degree in P ∪ X
    let pivot = p
        .union(x)
        .max_by_key(|v| g.get(*v).map_or(0, |neighbors| neighbors.len()))
        .cloned();

    if let Some(pivot_vertex) = pivot {
        let neighbors = g.get(&pivot_vertex).cloned().unwrap_or_default();
        let candidates: Vec<String> = p.difference(&neighbors).cloned().collect();

        for v in candidates {
            // New R is R ∪ {v}
            let mut new_r = r.clone();
            new_r.insert(v.clone());

            // New P is P ∩ N(v)
            let neighbors_v = g.get(&v).cloned().unwrap_or_default();
            let mut new_p = p
                .intersection(&neighbors_v)
                .cloned()
                .collect::<HashSet<String>>();

            // New X is X ∩ N(v)
            let mut new_x = x
                .intersection(&neighbors_v)
                .cloned()
                .collect::<HashSet<String>>();

            // Recursive call
            bron_kerbosch_v2(&new_r, &mut new_p, &mut new_x, g, cliques);

            // Move v from P to X
            p.remove(&v);
            x.insert(v);
        }
    }
}

fn read_input() -> HashMap<String, HashSet<String>> {
    let mut network = HashMap::<String, HashSet<String>>::new();
    INPUT
        .lines()
        .flat_map(|l| l.split_once('-'))
        .for_each(|(comp1, comp2)| {
            network
                .entry(comp1.to_string())
                .or_insert(HashSet::<String>::new())
                .insert(comp2.to_string());
            network
                .entry(comp2.to_string())
                .or_insert(HashSet::<String>::new())
                .insert(comp1.to_string());
        });
    network
}
