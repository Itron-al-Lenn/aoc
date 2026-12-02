use std::collections::HashMap;

use advent_of_utils::{AocOption, Solution};
use itertools::Itertools;
#[allow(unused_imports)]
use lib::parser::Parse;

pub struct Day01;

impl Solution for Day01 {
    fn part1(&self, input: String) -> AocOption {
        let nums = input.by_line().as_int();
        let map = count(nums.into_iter());
        let sorted = sort(map);
        let result = sorted.rev().take(3).product();
        AocOption::Int(result)
    }

    fn part2(&self, input: String) -> AocOption {
        let nums = input.by_line().as_int();
        let map = count(nums.into_iter());
        let sorted = sort(map);
        let result = sorted.take(3).product();
        AocOption::Int(result)
    }
}

#[inline]
fn count(input: impl Iterator<Item = i64>) -> HashMap<i64, i64> {
    let mut map = HashMap::new();
    for i in input {
        *map.entry(i).or_default() += 1;
    }
    map
}

#[inline]
fn sort(map: HashMap<i64, i64>) -> impl DoubleEndedIterator<Item = i64> {
    map.into_iter().sorted_unstable_by_key(|a| a.1).map(|a| a.0)
}
