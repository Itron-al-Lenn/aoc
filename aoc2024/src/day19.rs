use advent_of_utils::{AocOption, Solution};
use std::collections::HashSet;

pub struct Day19;

impl Solution for Day19 {
    fn part1(&self, input: String) -> AocOption {
        let (towels_str, design_str) = input.split_once("\n\n").unwrap();
        let towels: HashSet<&str> = towels_str.split(", ").collect();
        design_str
            .lines()
            .filter(|design| is_possible(design, &towels))
            .count()
            .into()
    }

    fn part2(&self, input: String) -> AocOption {
        let (towels_str, design_str) = input.split_once("\n\n").unwrap();
        let towels: HashSet<&str> = towels_str.split(", ").collect();
        design_str
            .lines()
            .map(|design| possible_amount(design, &towels))
            .sum::<i64>()
            .into()
    }
}

fn is_possible(design: &str, towels: &HashSet<&str>) -> bool {
    if design.is_empty() {
        return true;
    }

    for towel in towels {
        if design.ends_with(towel) && is_possible(&design[..design.len() - towel.len()], towels) {
            return true;
        }
    }
    false
}

fn possible_amount(design: &str, towels: &HashSet<&str>) -> i64 {
    let mut dp = vec![0_i64; design.len() + 1];
    dp[0] = 1; // empty string can be formed in 1 way

    for i in 0..=design.len() {
        if dp[i] == 0 {
            continue;
        } // Skip if we can't form this prefix

        for towel in towels {
            if i + towel.len() <= design.len() && &design[i..i + towel.len()] == *towel {
                dp[i + towel.len()] += dp[i];
            }
        }
    }

    dp[design.len()]
}
