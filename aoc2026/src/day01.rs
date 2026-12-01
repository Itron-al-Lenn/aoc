use std::collections::HashMap;

use advent_of_utils::{AocOption, Solution};
use itertools::Itertools;
#[allow(unused_imports)]
use lib::parser::by_line;

pub struct Day01;

impl Solution for Day01 {
    fn part1(&self, input: String) -> AocOption {
        let parsed = by_line(input);
        let nums = parsed
            .iter()
            .map(|s| -> i64 { s.parse().expect("Not num") });
        let mut map: HashMap<i64, i64> = HashMap::new();
        for n in nums {
            *map.entry(n).or_default() += 1;
        }
        let sorted = map.into_iter().sorted_by(|a, b| a.1.cmp(&b.1)).rev();
        let result = sorted.take(3).map(|a| a.0).product();
        AocOption::Int(result)
    }

    fn part2(&self, input: String) -> AocOption {
        let parsed = by_line(input);
        let nums = parsed
            .iter()
            .map(|s| -> i64 { s.parse().expect("Not num") });
        let mut map: HashMap<i64, i64> = HashMap::new();
        for n in nums {
            *map.entry(n).or_default() += 1;
        }
        let sorted = map.into_iter().sorted_by(|a, b| a.1.cmp(&b.1));
        let result = sorted.take(3).map(|a| a.0).product();
        AocOption::Int(result)
    }
}
