use regex::Regex;
use std::collections::HashMap;
use std::fs::read_to_string;
use std::time::Instant;

const INPUT_FILE: &str = "./days/day13/input.txt";

fn main() {
    let input = read_to_string(INPUT_FILE).unwrap();

    let start: Instant = Instant::now();
    let result = part_1(&input);
    println!("Part 1 result: {result}");
    println!("Time: {:?}", start.elapsed());

    let start: Instant = Instant::now();
    let result = part_2(&input);
    println!("Part 2 result: {result}");
    println!("Time: {:?}", start.elapsed());
}

fn part_1(input: &str) -> usize {
    let re = Regex::new(concat!(
        r"Button A: X\+(?<a_x_inc>\d+), Y\+(?<a_y_inc>\d+)\n",
        r"Button B: X\+(?<b_x_inc>\d+), Y\+(?<b_y_inc>\d+)\n",
        r"Prize: X=(?<x_goal>\d+), Y=(?<y_goal>\d+)\n",
    ))
    .unwrap();
    let mut sum = 0;
    for capture in re.captures_iter(input) {
        let min_tokens = min_tokens(
            capture["a_x_inc"]
                .parse::<usize>()
                .expect("should be number"),
            capture["a_y_inc"]
                .parse::<usize>()
                .expect("should be number"),
            capture["b_x_inc"]
                .parse::<usize>()
                .expect("should be number"),
            capture["b_y_inc"]
                .parse::<usize>()
                .expect("should be number"),
            capture["x_goal"]
                .parse::<usize>()
                .expect("should be number"),
            capture["y_goal"]
                .parse::<usize>()
                .expect("should be number"),
        );
        println!("min tokens: {:?}", min_tokens);
        sum += min_tokens.unwrap_or(0);
    }
    sum
}

fn part_2(input: &str) -> usize {
    let re = Regex::new(concat!(
        r"Button A: X\+(?<a_x_inc>\d+), Y\+(?<a_y_inc>\d+)\n",
        r"Button B: X\+(?<b_x_inc>\d+), Y\+(?<b_y_inc>\d+)\n",
        r"Prize: X=(?<x_goal>\d+), Y=(?<y_goal>\d+)\n",
    ))
    .unwrap();
    let mut sum = 0;
    for capture in re.captures_iter(input) {
        let mut cache = HashMap::<(usize, usize), Option<usize>>::new();
        let min_tokens = min_tokens(
            capture["a_x_inc"]
                .parse::<usize>()
                .expect("should be number"),
            capture["a_y_inc"]
                .parse::<usize>()
                .expect("should be number"),
            capture["b_x_inc"]
                .parse::<usize>()
                .expect("should be number"),
            capture["b_y_inc"]
                .parse::<usize>()
                .expect("should be number"),
            capture["x_goal"]
                .parse::<usize>()
                .expect("should be number")
                + 10000000000000,
            capture["y_goal"]
                .parse::<usize>()
                .expect("should be number")
                + 10000000000000,
        );
        sum += min_tokens.unwrap_or(0);
        // println!("min tokens: {:?}", min_tokens);
    }
    sum
}

fn min_tokens(
    a_x_inc: usize,
    a_y_inc: usize,
    b_x_inc: usize,
    b_y_inc: usize,
    x_goal: usize,
    y_goal: usize,
) -> Option<usize> {
    let denom = (a_x_inc * b_y_inc).abs_diff(a_y_inc * b_x_inc);
    let a_nom = (x_goal * b_y_inc).abs_diff(y_goal * b_x_inc);
    let b_nom = (y_goal * a_x_inc).abs_diff(x_goal * a_y_inc);
    if a_nom % denom == 0 && b_nom % denom == 0 {
        Some(a_nom / denom * 3 + b_nom / denom)
    } else {
        None
    }
}

// fn min_tokens(
//     a_x_inc: usize,
//     a_y_inc: usize,
//     b_x_inc: usize,
//     b_y_inc: usize,
//     x_goal: usize,
//     y_goal: usize,
// ) -> Option<usize> {
//     let mut solutions = Vec::<(usize, usize)>::new();
//     for a_count in 0..100 {
//         for b_count in 0..100 {
//             if a_x_inc * a_count + b_x_inc * b_count == x_goal
//                 && a_y_inc * a_count + b_y_inc * b_count == y_goal
//             {
//                 solutions.push((a_count, b_count));
//             }
//         }
//     }
//     solutions
//         .iter()
//         .map(|(a_count, b_count)| a_count * 3 + b_count)
//         .min()
// }

// fn min_tokens(
//     a_x_inc: usize,
//     a_y_inc: usize,
//     b_x_inc: usize,
//     b_y_inc: usize,
//     x_goal: usize,
//     y_goal: usize,
//     cache: &mut HashMap<(usize, usize), Option<usize>>,
// ) -> Option<usize> {
//     // println!("Solving for x={x_goal}, y={y_goal}");
//     if cache.contains_key(&(x_goal, y_goal)) {
//         return *cache.get(&(x_goal, y_goal)).unwrap();
//     }

//     let ret = if x_goal == 0 && y_goal == 0 {
//         Some(0)
//     } else {
//         let try_a = if x_goal >= a_x_inc && y_goal >= a_y_inc {
//             min_tokens(
//                 a_x_inc,
//                 a_y_inc,
//                 b_x_inc,
//                 b_y_inc,
//                 x_goal - a_x_inc,
//                 y_goal - a_y_inc,
//                 cache,
//             )
//         } else {
//             None
//         };
//         let try_b = if x_goal >= b_x_inc && y_goal >= b_y_inc {
//             min_tokens(
//                 a_x_inc,
//                 a_y_inc,
//                 b_x_inc,
//                 b_y_inc,
//                 x_goal - b_x_inc,
//                 y_goal - b_y_inc,
//                 cache,
//             )
//         } else {
//             None
//         };
//         if try_a.is_some() && try_b.is_some() {
//             Some((try_a.unwrap() + 3).min(try_b.unwrap() + 1))
//         } else if try_a.is_some() {
//             Some(try_a.unwrap() + 3)
//         } else if try_b.is_some() {
//             Some(try_b.unwrap() + 1)
//         } else {
//             None
//         }
//     };

//     cache.insert((x_goal, y_goal), ret);
//     return ret;
// }
