use advent_of_utils::{AocOption, Solution};
use lib::parser::by_line_and_empty_line;

pub struct Day12;

impl Solution for Day12 {
    fn part1(&self, input: String) -> AocOption {
        let blocks = by_line_and_empty_line(input);

        let shapes: Vec<usize> = blocks
            .iter()
            .filter(|block| block[0].contains(':'))
            .map(|block| {
                let mut lines = block.iter();
                let _ = lines.next();
                let shape: usize = lines.map(|s| s.chars().filter(|c| *c == '#').count()).sum();
                shape
            })
            .collect();

        blocks
            .last()
            .unwrap()
            .iter()
            .filter(|line| {
                let (sizes, nums_str) = line.split_once(": ").unwrap();
                let sizes = sizes.split_once('x').unwrap();
                let sizes = sizes.0.parse::<usize>().unwrap() * sizes.1.parse::<usize>().unwrap();
                let nums: usize = nums_str
                    .split_ascii_whitespace()
                    .enumerate()
                    .map(|(i, s)| s.parse::<usize>().unwrap() * shapes[i])
                    .sum();
                sizes >= nums
            })
            .count()
            .into()
    }

    fn part2(&self, _: String) -> AocOption {
        "Sorry Yves.... Du bechunsch nu äs Mail".into()
    }
}
