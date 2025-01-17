use std::time::Instant;

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let (map, track) = trace_map();

    let start = Instant::now();
    println!("Result for part 1: {}", part_1(&map, &track));
    println!("Elapsed time: {:?}", start.elapsed());

    let start = Instant::now();
    println!("Result for part 2: {}", part_2(&map, &track));
    println!("Elapsed time: {:?}", start.elapsed());
}

fn part_1(map: &[Vec<char>], track: &[Coord]) -> usize {
    let mut total = 0;
    for i in (0..track.len() - 1) {
        for j in (i + 1..track.len()) {
            let dist = distance(track[i], track[j]);
            if dist <= 2 && dist > 1 && j - i - dist >= 100 {
                total += 1;
            }
        }
    }
    total
}

fn part_2(map: &[Vec<char>], track: &[Coord]) -> usize {
    let mut total = 0;
    for i in (0..track.len() - 1) {
        for j in (i + 1..track.len()) {
            let dist = distance(track[i], track[j]);
            if dist <= 20 && dist > 1 && j - i - dist >= 100 {
                total += 1;
            }
        }
    }
    total
}

fn distance(c1: Coord, c2: Coord) -> usize {
    c1.0.abs_diff(c2.0) + c1.1.abs_diff(c2.1)
}

type Coord = (usize, usize);

fn trace_map() -> (Vec<Vec<char>>, Vec<Coord>) {
    let mut start = None;
    let mut end = None;

    let mut map = INPUT
        .lines()
        .enumerate()
        .map(|(i, line)| {
            line.chars()
                .enumerate()
                .map(|(j, c)| {
                    if c == 'S' {
                        start = Some((i, j));
                    }
                    if c == 'E' {
                        end = Some((i, j));
                    }
                    c
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    match (start, end) {
        (Some(start), Some(end)) => {
            let mut track = Vec::<Coord>::new();

            let mut curr = start;
            while curr != end {
                track.push(curr);
                map[curr.0][curr.1] = 'X';

                if ['.', 'E'].contains(&map[curr.0 - 1][curr.1]) {
                    curr = (curr.0 - 1, curr.1);
                } else if ['.', 'E'].contains(&map[curr.0 + 1][curr.1]) {
                    curr = (curr.0 + 1, curr.1);
                } else if ['.', 'E'].contains(&map[curr.0][curr.1 - 1]) {
                    curr = (curr.0, curr.1 - 1);
                } else if ['.', 'E'].contains(&map[curr.0][curr.1 + 1]) {
                    curr = (curr.0, curr.1 + 1);
                }
            }
            track.push(curr);

            (map, track)
        }
        _ => panic!("Didn't find start or end"),
    }
}
