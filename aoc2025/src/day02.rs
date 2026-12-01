use std::ops::RangeInclusive;

use advent_of_utils::{AocOption, Solution};

pub struct Day02;

impl Solution for Day02 {
    fn part1(&self, input: String) -> AocOption {
        let invalids = input
            .split_terminator(',')
            .filter_map(|s| s.rsplit_once("-"))
            .map(|(s1, s2)| ranges(s1, s2))
            .flatten()
            .filter(|i| invalid(*i));
        invalids.sum::<i64>().into()
    }

    fn part2(&self, input: String) -> AocOption {
        let invalids = input
            .split_terminator(',')
            .filter_map(|s| s.rsplit_once("-"))
            .map(|(s1, s2)| ranges(s1, s2))
            .flatten()
            .filter(|i| invalid2(*i));
        invalids.sum::<i64>().into()
    }
}

fn ranges(s1: &str, s2: &str) -> RangeInclusive<i64> {
    let i1 = s1.trim_ascii().parse().expect("Failed s1");
    let i2 = s2.trim_ascii().parse().expect("Failed s2");
    i1..=i2
}

fn invalid(i: i64) -> bool {
    let s: String = i.to_string();
    let length = s.chars().count();
    if length % 2 == 0 {
        let (s1, s2) = s.split_at(length / 2);
        s1 == s2
    } else {
        false
    }
}

fn invalid2(i: i64) -> bool {
    let s: String = i.to_string();
    let length = s.chars().count();

    for sub_length in 1..=(length / 2) {
        if length % sub_length != 0 {
            continue;
        }

        let substring = &s[..sub_length];
        if substring.repeat(length / sub_length) == s {
            return true;
        }
    }
    false
}
