use advent_of_utils::{AocOption, Solution};
use std::collections::HashMap;

pub struct Day11;

impl Solution for Day11 {
    fn part1(&self, input: String) -> AocOption {
        let stones = input
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .fold(HashMap::new(), |mut map, num| {
                *map.entry(num).or_insert(0) += 1;
                map
            });
        let result = simulate_stones(stones, 25);
        result.values().copied().sum::<i64>().into()
    }

    fn part2(&self, input: String) -> AocOption {
        let stones = input
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .fold(HashMap::new(), |mut map, num| {
                *map.entry(num).or_insert(0) += 1;
                map
            });
        let result = simulate_stones(stones, 75);
        result.values().copied().sum::<i64>().into()
    }
}

fn simulate_stones(mut stones: HashMap<u64, i64>, iterations: usize) -> HashMap<u64, i64> {
    for _ in 0..iterations {
        let mut new_stones = HashMap::new();
        for (&stone, &count) in stones.iter() {
            process_stone(stone, count, &mut new_stones);
        }
        stones = new_stones;
    }
    stones
}

fn process_stone(stone: u64, count: i64, new_stones: &mut HashMap<u64, i64>) {
    match stone {
        0 => {
            *new_stones.entry(1).or_insert(0) += count;
        }
        stone => {
            let digits = count_digits(stone);
            if digits % 2 == 0 {
                let (first, second) = split_number_fast(stone, digits);
                *new_stones.entry(first).or_insert(0) += count;
                *new_stones.entry(second).or_insert(0) += count;
            } else {
                *new_stones.entry(stone.wrapping_mul(2024)).or_insert(0) += count;
            }
        }
    }
}

fn count_digits(mut n: u64) -> usize {
    let mut count = 1;
    while n >= 10 {
        n /= 10;
        count += 1;
    }
    count
}

fn split_number_fast(num: u64, digit_count: usize) -> (u64, u64) {
    let mid = digit_count / 2;
    let divisor = 10u64.pow(mid as u32);
    let second = num % divisor;
    let first = num / divisor;
    (first, second)
}
