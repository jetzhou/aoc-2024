use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs::read_to_string;
use std::time::Instant;

const INPUT: &str = "./days/day9/input.txt";

fn main() {
    let disk = match read_to_string(INPUT) {
        Ok(s) => s.trim().to_string(),
        Err(e) => panic!("Unable to read file {INPUT}"),
    };
    let start: Instant = Instant::now();
    println!("part 1 result: {}", part1(&disk));
    println!("Time: {:?}", start.elapsed());

    let start: Instant = Instant::now();
    println!("part 2 result: {}", part2(&disk));
    println!("Time: {:?}", start.elapsed());
}

fn part1(disk: &str) -> usize {
    let mut blocks = expand_disk(disk).0;
    let mut free_ptr = 0;
    let mut file_ptr = blocks.len();
    loop {
        free_ptr = find_next_free_block(&blocks, free_ptr);
        file_ptr = find_next_file_block(&blocks, file_ptr);
        if free_ptr > file_ptr {
            break;
        }
        blocks[free_ptr] = blocks[file_ptr];
        blocks[file_ptr] = None;
    }

    let mut check_sum = 0;
    for (i, file_id) in blocks.iter().enumerate() {
        if file_id.is_some() {
            check_sum += i * file_id.unwrap();
        } else {
            break;
        }
    }

    check_sum
}

fn part2(disk: &str) -> usize {
    let (mut blocks, infos, mut spaces) = expand_disk(disk);

    // infos is alrady sorted from min id to max id
    for info in infos.iter().rev() {
        let FileInfo { id, size, index } = *info;
        if let Some(free_space) = spaces
            .iter()
            .take_while(|space| space.index < index)
            .find(|space| space.size >= size)
            .copied()
        {
            let SpaceInfo {
                size: free_size,
                index: free_index,
            } = free_space;

            blocks[free_index..free_index + size].fill(Some(id));
            blocks[index..index + size].fill(None);

            // once we find a free_space and use it, we need to remove it, and if there is partial sum
            // left, put it back into the inventory
            spaces.remove(&free_space);
            if free_size > size {
                spaces.insert(SpaceInfo {
                    size: free_size - size,
                    index: free_index + size,
                });
            }
        }
    }

    let mut check_sum = 0;
    for (i, file_id) in blocks.iter().enumerate() {
        if file_id.is_some() {
            check_sum += i * file_id.unwrap();
        }
    }

    check_sum
}

fn print_blocks(blocks: &Vec<Option<usize>>) {
    println!(
        "{}",
        blocks
            .iter()
            .map(|opt| match opt {
                Some(n) => n.to_string(),
                None => ".".to_string(),
            })
            .collect::<Vec<_>>()
            .join("")
    );
}

fn find_next_free_block(blocks: &Vec<Option<usize>>, prev_index: usize) -> usize {
    match blocks[(prev_index + 1)..]
        .iter()
        .position(|content| content.is_none())
    {
        Some(i) => i + prev_index + 1,
        None => panic!("Somehow can't find free blocks but till in loop"),
    }
}

fn find_next_file_block(blocks: &Vec<Option<usize>>, prev_index: usize) -> usize {
    match blocks[0..prev_index]
        .iter()
        .rposition(|content| content.is_some())
    {
        Some(i) => i,
        None => panic!("Somehow can't find free blocks but till in loop"),
    }
}

#[derive(Debug)]
struct FileInfo {
    id: usize,
    size: usize,
    index: usize,
}

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
struct SpaceInfo {
    index: usize,
    size: usize,
}

impl Ord for SpaceInfo {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.index
            .cmp(&other.index)
            .then_with(|| self.size.cmp(&other.size))
    }
}

impl PartialOrd for SpaceInfo {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(&other))
    }
}

fn expand_disk(disk: &str) -> (Vec<Option<usize>>, Vec<FileInfo>, BTreeSet<SpaceInfo>) {
    let mut blocks = Vec::<Option<usize>>::new();
    let mut infos = Vec::<FileInfo>::new();
    let mut spaces = BTreeSet::<SpaceInfo>::new();

    for (i, size) in disk.chars().enumerate() {
        let size = size.to_digit(10).expect("Should be digit") as usize;
        if i % 2 == 0 {
            let file_id = i / 2;
            infos.push(FileInfo {
                id: file_id,
                size,
                index: blocks.len(),
            });
            blocks.extend(vec![Some(file_id); size]);
        } else {
            spaces.insert(SpaceInfo {
                size,
                index: blocks.len(),
            });
            blocks.extend(vec![None; size]);
        }
    }

    (blocks, infos, spaces)
}
