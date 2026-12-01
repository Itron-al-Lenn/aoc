use advent_of_utils::{AocOption, Solution};
use itertools::Itertools;
use std::collections::HashMap;

pub struct Day22;

impl Solution for Day22 {
    fn part1(&self, input: String) -> AocOption {
        input
            .lines()
            .map(|line| calc_secret_number(line.parse().unwrap()))
            .sum::<i64>()
            .into()
    }

    fn part2(&self, input: String) -> AocOption {
        let numbers = input
            .lines()
            .map(|line| line.parse().unwrap())
            .collect_vec();

        find_pattern_maximum(numbers).into()
    }
}

fn transform_number(number: i64) -> i64 {
    let mut n = number;
    n = ((n * 64) ^ n) % 16777216;
    n = ((n / 32) ^ n) % 16777216;
    n = ((n * 2048) ^ n) % 16777216;
    n
}

fn calc_secret_number(initial: i64) -> i64 {
    let mut number = initial;
    for _ in 0..2000 {
        number = transform_number(number);
    }
    number
}

type Pattern = (i64, i64, i64, i64);

fn find_pattern_maximum(initials: Vec<i64>) -> Option<i64> {
    let mut all_patterns: HashMap<Pattern, i64> = HashMap::new();

    for mut number in initials {
        let mut patterns: HashMap<Pattern, i64> = HashMap::new();
        let mut last_digit = number % 10;
        let mut changes = Vec::new();

        for _ in 0..4 {
            number = transform_number(number);
            let new_digit = number % 10;
            changes.push(new_digit - last_digit);
            last_digit = new_digit;
        }

        let mut current_pattern = (changes[3], changes[2], changes[1], changes[0]);

        for _ in 4..2000 {
            number = transform_number(number);
            let new_digit = number % 10;
            let change = new_digit - last_digit;

            current_pattern = (
                change,
                current_pattern.0,
                current_pattern.1,
                current_pattern.2,
            );

            patterns
                .entry(current_pattern)
                .and_modify(|_| {})
                .or_insert(new_digit);

            last_digit = new_digit;
        }
        patterns.into_iter().for_each(|(k, v)| {
            all_patterns
                .entry(k)
                .and_modify(|sum| *sum += v)
                .or_insert(v);
        });
    }

    all_patterns.values().max().copied()
}
