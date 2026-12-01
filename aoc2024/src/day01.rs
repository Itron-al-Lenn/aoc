use advent_of_utils::{AocOption, Solution};

pub struct Day01;

impl Solution for Day01 {
    fn part1(&self, input: String) -> AocOption {
        let mut first = Vec::new();
        let mut second = Vec::new();
        for line in input.lines() {
            let mut digits = line
                .split_whitespace()
                .filter_map(|c| -> Option<i32> { c.to_string().parse::<i32>().ok() });
            first.push(digits.next().unwrap());
            second.push(digits.next().unwrap());
        }
        first.sort();
        second.sort();
        first
            .iter()
            .enumerate()
            .map(|(i, v)| -> i32 { (v - second[i]).abs() })
            .sum::<i32>()
            .into()
    }

    fn part2(&self, input: String) -> AocOption {
        let mut first = Vec::new();
        let mut second = Vec::new();
        for line in input.lines() {
            let mut digits = line
                .split_whitespace()
                .filter_map(|c| -> Option<i32> { c.to_string().parse::<i32>().ok() });
            first.push(digits.next().unwrap());
            second.push(digits.next().unwrap());
        }
        first
            .iter()
            .map(|v| -> i32 { *v * second.iter().filter(|v2| **v2 == *v).count() as i32 })
            .sum::<i32>()
            .into()
    }
}
