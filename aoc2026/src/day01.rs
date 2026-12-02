use advent_of_utils::{AocOption, Solution};
use lib::parser::Parse;

pub struct Day01;

impl Solution for Day01 {
    fn part1(&self, input: String) -> AocOption {
        let nums = input.by_line().parse_as();
        let map = count(nums.into_iter());
        let result: u64 = sort(map).rev().take(3).product();
        AocOption::Int(result.try_into().unwrap())
    }

    fn part2(&self, input: String) -> AocOption {
        let nums = input.by_line().parse_as();
        let map = count(nums.into_iter());
        let result: u64 = sort(map).take(3).product();
        AocOption::Int(result.try_into().unwrap())
    }
}

#[inline]
fn count(input: impl Iterator<Item = usize>) -> [u64; 1000] {
    let mut map = [0; 1000];
    for i in input {
        map[i] += 1;
    }
    map
}

#[inline]
fn sort(map: [u64; 1000]) -> impl DoubleEndedIterator<Item = u64> {
    let mut pairs: [(u64, u64); 1000] = core::array::from_fn(|v| (map[v], v as u64));
    pairs.sort_unstable();
    pairs.into_iter().filter(|&(c, _)| c > 0).map(|(_, v)| v)
}
