use chrono::Local;
use rayon::ThreadPoolBuilder;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::available_parallelism;
use std::time::Instant;

fn main() {
    let start = Instant::now();
    println!("Result for part 1: {}", part_1());
    println!("Elapsed time: {:?}", start.elapsed());

    let start = Instant::now();
    println!("Result for part 2: {}", part_2());
    println!("Elapsed time: {:?}", start.elapsed());
}

fn part_1() -> String {
    let mut computer = Computer::new(
        // 47719761,
        // 47719761 / 8 / 8 / 8 / 8 / 8 / 8 / 8 / 8,
        // 108027017438992,
        108095736905727,
        0,
        0,
        vec![2, 4, 1, 5, 7, 5, 0, 3, 4, 1, 1, 6, 5, 5, 3, 0],
    );

    while computer.step() {
        // let mut input = String::new();
        // io::stdin()
        //     .read_line(&mut input)
        //     .expect("Failed to read line");

        // if input.trim().is_empty() {
        //     println!("Continuing...");
        // } else {
        //     println!("You entered something. Press Enter only to continue.");
        // }
    }
    computer.output_str()
}

fn part_2() -> usize {
    // let range = (108027017428992, 108095736905727);
    let range = (117440 - 100, 117440 + 100);
    let pool_size = available_parallelism().unwrap().get();
    let pool = ThreadPoolBuilder::new()
        .num_threads(pool_size)
        .build()
        .unwrap();

    // let counter = Arc::new(AtomicUsize::new(0));
    pool.scope(|scope| {
        for thread_num in 0..pool_size {
            // let counter = counter.clone();
            scope.spawn(move |_| {
                // let program = vec![2, 4, 1, 5, 7, 5, 0, 3, 4, 1, 1, 6, 5, 5, 3, 0];
                let program = vec![0, 3, 5, 4, 3, 0];
                for reg_a in ((range.0 + thread_num)..range.1).step_by(pool_size) {
                    if try_input(reg_a, &program) {
                        println!("FOUND IT: {}", reg_a);
                    }
                    // let count = counter.fetch_add(1, Ordering::SeqCst);
                    // if count % 100000000 == 0 {
                    //     let date = Local::now();
                    //     println!(
                    //         "{}: Tested {} numbers",
                    //         date.format("%Y-%m-%d %H:%M:%S"),
                    //         count
                    //     );
                    // }
                }
            });
        }
    });
    0
}

// fn part_2() -> usize {
//     let max_reg_a = 108027017428992;
//     let program = vec![2, 4, 1, 5, 7, 5, 0, 3, 4, 1, 1, 6, 5, 5, 3, 0];

//     let mut reg_a = 108027017428992;
//     while reg_a < max_reg_a {
//         if reg_a % 10000000 == 0 {
//             println!("Tried up to {reg_a}");
//         }
//         if try_input(reg_a, &program) {
//             return reg_a;
//         }
//         reg_a += 1;
//     }
//     panic!("Didn't find a result");
// }

fn try_input(reg_a: usize, output: &Vec<u8>) -> bool {
    let max_steps = 145;
    let mut computer = Computer::new(reg_a, 0, 0, output.clone());
    let expected = output.iter().map(|i| i.to_string()).collect::<String>();

    let mut step = 0;
    while step < max_steps && computer.step() {
        if computer.output.len() > 0 {
            let current = computer
                .output
                .iter()
                .map(|i| i.to_string())
                .collect::<String>();
            if expected == current {
                return true;
            }
            if !expected.starts_with(&current) {
                return false;
            }
        }
        step += 1;
    }
    // println!(
    //     "{reg_a} failed after {step} steps with output: {:?}",
    //     computer.output_str()
    // );
    return false;
}

#[derive(Debug)]
struct Computer {
    reg_a: usize,
    reg_b: usize,
    reg_c: usize,

    program: Vec<u8>,

    ptr: usize,
    output: Vec<u8>,
}

impl Computer {
    fn new(reg_a: usize, reg_b: usize, reg_c: usize, program: Vec<u8>) -> Self {
        Self {
            reg_a,
            reg_b,
            reg_c,
            program,
            ptr: 0,
            output: Vec::<u8>::new(),
        }
    }

    fn output_str(&self) -> String {
        self.output
            .iter()
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(",")
    }

    fn step_back(&mut self, output: u8) {}

    fn step(&mut self) -> bool {
        if self.ptr >= self.program.len() {
            return false;
        }

        let opcode = self.program[self.ptr];
        let operand = self.program[self.ptr + 1];
        // println!(
        //     "reg_a={}\nreg_b={}\nreg_c={}",
        //     self.reg_a, self.reg_b, self.reg_c
        // );
        // println!(
        //     "Stepping with ptr={}  => ({}, {})",
        //     self.ptr, opcode, operand
        // );
        match opcode {
            // adv
            0 => self.reg_a = self.reg_a / (2 as usize).pow(self.translate_combo(operand) as u32),
            // bxl
            1 => self.reg_b = self.reg_b ^ (operand as usize),
            // bst
            2 => self.reg_b = self.translate_combo(operand) % 8,
            // jnz
            3 => (),
            // bxc
            4 => self.reg_b = self.reg_b ^ self.reg_c,
            // out
            5 => self.output.push((self.translate_combo(operand) % 8) as u8),
            // bdv
            6 => self.reg_b = self.reg_a / (2 as usize).pow(self.translate_combo(operand) as u32),
            // cdv
            7 => self.reg_c = self.reg_a / (2 as usize).pow(self.translate_combo(operand) as u32),
            _ => panic!("Illegal operand {operand}"),
        }
        match opcode {
            0 | 1 | 2 | 4 | 5 | 6 | 7 => self.ptr += 2,
            3 => {
                if self.reg_a == 0 {
                    self.ptr += 2;
                } else {
                    self.ptr = (operand as usize);
                }
            }
            _ => panic!("Illegal operand {operand}"),
        }

        true
    }

    fn translate_combo(&self, operand: u8) -> usize {
        match operand {
            0 | 1 | 2 | 3 => operand as usize,
            4 => self.reg_a,
            5 => self.reg_b,
            6 => self.reg_c,
            _ => panic!("Illegal operand {operand}"),
        }
    }
}
