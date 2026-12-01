use advent_of_utils::{AocOption, Solution};
use itertools::Itertools;
#[allow(unused_imports)]
use lib::parser::by_line;

pub struct Day01;

impl Solution for Day01 {
    fn part1(&self, input: String) -> AocOption {
        let input = by_line(input);
        let mut previous = usize::MAX;
        let mut count = 0;
        for n in input {
            let i = n.parse().expect("Not a num");
            if i > previous {
                count += 1;
            }
            previous = i;
        }
        AocOption::Int(count)
    }

    fn part2(&self, input: String) -> AocOption {
        let input = by_line(input)
            .into_iter()
            .map(|s| s.parse::<usize>().expect("Not a num"));
        let mut previous = usize::MAX;
        let mut count = 0;
        for n in input.tuple_windows() {
            let (a, b, c) = n;
            let i = a + b + c;
            if i > previous {
                count += 1;
            }
            previous = i;
        }
        AocOption::Int(count)
    }
}
