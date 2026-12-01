use advent_of_utils::{AocOption, Solution};
use lib::parser::by_line_and_empty_line;

pub struct Day05;

impl Solution for Day05 {
    fn part1(&self, input: String) -> AocOption {
        let inputs = by_line_and_empty_line(input);
        let mut ranges = inputs[0]
            .iter()
            .map(|s| -> (i64, i64) {
                let (s0, s1) = s.split_once('-').expect("Not a range");
                let i0: i64 = s0.parse().expect("Not valid number 1");
                let i1: i64 = s1.parse().expect("Not valid number 2");
                (i0, i1)
            })
            .collect::<Vec<(i64, i64)>>();
        ranges.sort_by_key(|r| r.0);
        let merged_ranges =
            ranges
                .into_iter()
                .fold::<Vec<(i64, i64)>, _>(Vec::new(), |mut acc, (start, end)| {
                    if let Some((_, last)) = acc.last_mut() {
                        if start <= *last + 1 {
                            *last = (*last).max(end);
                            return acc;
                        }
                    }
                    acc.push((start, end));
                    acc
                });
        let numbers = inputs[1]
            .iter()
            .map(|s| -> i64 { s.parse().expect("Not a valid number") });
        numbers
            .filter(|i| merged_ranges.iter().any(|(s, e)| i >= s && i <= e))
            .count()
            .into()
    }

    fn part2(&self, input: String) -> AocOption {
        let inputs = by_line_and_empty_line(input);
        let mut ranges = inputs[0]
            .iter()
            .map(|s| -> (i64, i64) {
                let (s0, s1) = s.split_once('-').expect("Not a range");
                let i0: i64 = s0.parse().expect("Not valid number 1");
                let i1: i64 = s1.parse().expect("Not valid number 2");
                (i0, i1)
            })
            .collect::<Vec<(i64, i64)>>();
        ranges.sort_by_key(|r| r.0);
        let merged_ranges =
            ranges
                .into_iter()
                .fold::<Vec<(i64, i64)>, _>(Vec::new(), |mut acc, (start, end)| {
                    if let Some((_, last)) = acc.last_mut() {
                        if start <= *last + 1 {
                            *last = (*last).max(end);
                            return acc;
                        }
                    }
                    acc.push((start, end));
                    acc
                });
        merged_ranges
            .iter()
            .map(|(a, b)| b - a + 1)
            .sum::<i64>()
            .into()
    }
}
