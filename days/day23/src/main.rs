use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let start = Instant::now();
    println!("Result for part 1: {:?}", part_1());
    println!("Elapsed time: {:?}", start.elapsed());

    let start = Instant::now();
    println!("Result for part 2: {:?}", part_2());
    println!("Elapsed time: {:?}", start.elapsed());
}

fn part_1() -> usize {
    let mut network = HashMap::<&str, HashSet<&str>>::new();
    INPUT
        .lines()
        .flat_map(|l| l.split_once('-'))
        .for_each(|(comp1, comp2)| {
            network
                .entry(comp1)
                .or_insert(HashSet::<&str>::new())
                .insert(comp2);
            network
                .entry(comp2)
                .or_insert(HashSet::<&str>::new())
                .insert(comp1);
        });

    let triplets = network
        .iter()
        .flat_map(|(&comp, &ref connected)| {
            let mut inner = HashSet::<String>::new();
            let iter = connected.iter().collect::<Vec<_>>();
            for i in (0..iter.len() - 1) {
                for j in (i + 1..iter.len()) {
                    let neighbor1 = *iter[i];
                    let neighbor2 = *iter[j];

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
        .collect::<HashSet<_>>();

    triplets.len()
}

fn part_2() -> String {
    let mut network = HashMap::<&str, HashSet<&str>>::new();
    INPUT
        .lines()
        .flat_map(|l| l.split_once('-'))
        .for_each(|(comp1, comp2)| {
            network
                .entry(comp1)
                .or_insert(HashSet::<&str>::new())
                .insert(comp2);
            network
                .entry(comp2)
                .or_insert(HashSet::<&str>::new())
                .insert(comp1);
        });

    let mut clusters = HashSet::<Vec<&str>>::new();
    for (comp, connected) in network {}

    "".to_string()
}
// fn part_2() -> String {
//     let mut comp_to_clusters = HashMap::<String, SharedHashSet>::new();
//     let mut network = HashMap::<&str, HashSet<&str>>::new();

//     INPUT
//         .lines()
//         .flat_map(|l| l.split_once('-'))
//         .for_each(|(comp1, comp2)| {
//             network
//                 .entry(comp1)
//                 .or_insert(HashSet::<&str>::new())
//                 .insert(comp2);
//             network
//                 .entry(comp2)
//                 .or_insert(HashSet::<&str>::new())
//                 .insert(comp1);

//             let cluster = {
//                 if !comp_to_clusters.contains_key(comp1) && !comp_to_clusters.contains_key(comp2) {
//                     // If neither key is present, create a new cluster
//                     let new_cluster = Rc::new(RefCell::new(HashSet::<String>::new()));
//                     comp_to_clusters.insert(comp1.to_string(), Rc::clone(&new_cluster));
//                     comp_to_clusters.insert(comp2.to_string(), Rc::clone(&new_cluster));
//                     new_cluster
//                 } else {
//                     // If one of the components already has an associated cluster, borrow it
//                     comp_to_clusters
//                         .get(comp1)
//                         .or_else(|| comp_to_clusters.get(comp2))
//                         .expect("At most one can be None")
//                         .clone()
//                 }
//             };

//             cluster.borrow_mut().insert(comp1.to_string());
//             cluster.borrow_mut().insert(comp2.to_string());

//             // once we finish adding the new computers, we make sure the cluster is linked to
//             // both
//             comp_to_clusters.insert(comp1.to_string(), Rc::clone(&cluster));
//             comp_to_clusters.insert(comp2.to_string(), Rc::clone(&cluster));
//         });

//     let clusters = comp_to_clusters
//         .values()
//         .map(|c| {
//             let mut cluster = c.borrow().iter().cloned().collect::<Vec<_>>();
//             cluster.sort();
//             cluster
//         })
//         .collect::<HashSet<_>>();
//     // dbg!(&clusters);

//     dbg!(clusters.iter().map(|c| c.len()).sum::<usize>());
//     dbg!(INPUT
//         .lines()
//         .flat_map(|l| l.split_once('-'))
//         .flat_map(|(c1, c2)| vec![c1, c2])
//         .collect::<HashSet<&str>>()
//         .len());

//     clusters
//         .iter()
//         .filter(|&cluster| {
//             for i in (0..cluster.len() - 1) {
//                 for j in (i + 1..cluster.len()) {
//                     let comp1 = cluster[i].as_str();
//                     let comp2 = cluster[j].as_str();
//                     if network.get(comp1).is_none_or(|c| !c.contains(comp2))
//                         || network.get(comp2).is_none_or(|c| !c.contains(comp1))
//                     {
//                         // println!("{} and {} are not connected", comp1, comp2);
//                         return false;
//                     }
//                 }
//             }
//             return true;
//         })
//         .max_by_key(|&cluster| cluster.len())
//         .expect("There should be at least one cluster")
//         .join(",")
// }

// type SharedHashSet = Rc<RefCell<HashSet<String>>>;
