use advent_of_utils::{AocOption, Solution};
use rayon::iter::{IntoParallelIterator, IntoParallelRefIterator, ParallelIterator};

pub struct Day17;

impl Solution for Day17 {
    fn part1(&self, input: String) -> AocOption {
        let a = input
            .lines()
            .next()
            .unwrap()
            .split(": ")
            .nth(1)
            .unwrap()
            .parse::<u64>()
            .unwrap();
        run_whole(a)
            .iter()
            .map(|n| n.to_string())
            .collect::<Vec<String>>()
            .join(",")
            .into()
    }

    fn part2(&self, input: String) -> AocOption {
        let ins: Vec<u8> = input
            .lines()
            .nth(4)
            .unwrap()
            .split(": ")
            .nth(1)
            .unwrap()
            .split(',')
            .map(|num| num.parse::<u8>().unwrap())
            .collect();

        let mut i: u64 = 1;
        let mut lower_bound = 0;
        let upper_bound;

        let mut found_start = false;

        loop {
            i = i.saturating_mul(8);

            let output = run_whole(i);

            if output.len() == ins.len() && !found_start {
                lower_bound = i / 2;
                found_start = true;
            }

            if output.len() > ins.len() && found_start {
                upper_bound = i;
                break;
            }
        }

        let chunks = divide_range(lower_bound, upper_bound, 100000000);

        let mut v: Vec<Chunk> = chunks
            .par_iter()
            .map(|(s, e)| Chunk {
                start: *s,
                end: *e,
                coeff_start: compare_vecs(&run_whole(*s), &ins)
                    + compare_vecs(&run_whole(*e), &ins),
            })
            .collect();

        v.sort_by_key(|a| a.coeff_start);
        v.reverse();

        for ch in v {
            let brute_force: Vec<u64> = (ch.start..ch.end)
                .into_par_iter()
                .filter(|&num| run_optimized(num, ins.clone()))
                .collect();
            if !brute_force.is_empty() {
                return brute_force[0].try_into().unwrap_or_default();
            }
        }
        AocOption::None
    }
}

fn run_whole(mut a: u64) -> Vec<u8> {
    let mut outputs: Vec<u8> = Vec::new();
    while a != 0 {
        let out;
        (a, out) = decompiled(a);
        outputs.push(out);
    }
    outputs
}

fn run_optimized(mut a: u64, ins: Vec<u8>) -> bool {
    let mut outputs: Vec<u8> = Vec::new();
    while a != 0 {
        let out;
        (a, out) = decompiled(a);

        if out != ins[outputs.len()] {
            return false;
        }
        outputs.push(out);
    }
    outputs.len() == ins.len()
}

fn decompiled(mut a: u64) -> (u64, u8) {
    let mut b = a % 8;
    b ^= 1;
    let c = a / 2_u64.pow(b.try_into().unwrap());
    a /= 2_u64.pow(3);
    b ^= 4;
    b ^= c;
    (a, (b % 8) as u8)
}

// fn decompiled(mut a: u64) -> (u64, u8) {
//     a /= 2_u64.pow(3);
//     (a, (a % 8) as u8)
// }

#[derive(Clone, Debug)]
struct Chunk {
    start: u64,
    end: u64,
    coeff_start: u64,
}

fn divide_range(start: u64, end: u64, n: u64) -> Vec<(u64, u64)> {
    if n == 0 {
        return vec![];
    }

    let range_size = (end - start) as f64;
    let chunk_size = (range_size / n as f64).ceil() as u64;

    (0..n)
        .map(|i| {
            let chunk_start = start + (i * chunk_size);
            let chunk_end = (start + ((i + 1) * chunk_size)).min(end);
            (chunk_start, chunk_end)
        })
        .collect()
}

fn compare_vecs(a: &[u8], b: &[u8]) -> u64 {
    a.iter()
        .enumerate()
        .map(|(i, v)| if b.get(i) == Some(v) { 1 } else { 0 })
        .sum()
}
