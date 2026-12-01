use advent_of_utils::{AocOption, Solution};
use lib::parser::Parse;

pub struct Day01;

impl Solution for Day01 {
    fn part1(&self, input: String) -> AocOption {
        let instructions = input
            .by_line()
            .into_iter()
            .map(|input| match input.split_at(1) {
                ("L", offset) => (true, offset.parse::<i64>().unwrap()),
                ("R", offset) => (false, offset.parse().unwrap()),
                _ => unreachable!(),
            });

        let heads = instructions.scan(50, |state, (left, offset)| {
            *state = if left {
                *state - offset
            } else {
                *state + offset
            } % 100;
            Some(*state)
        });

        heads.filter(|head| *head == 0).count().into()
    }

    fn part2(&self, input: String) -> AocOption {
        let instructions = input
            .by_line()
            .into_iter()
            .map(|input| match input.split_at(1) {
                ("L", offset) => (true, offset.parse::<i64>().unwrap()),
                ("R", offset) => (false, offset.parse().unwrap()),
                _ => unreachable!(),
            });

        let mut head = 50;
        let mut acc = 0;

        for instruction in instructions {
            let (left, mut offset) = instruction;
            while offset > 0 {
                head = if left { head - 1 } else { head + 1 } % 100;

                if head == 0 {
                    acc = acc + 1;
                }

                offset = offset - 1;
            }
        }
        acc.into()
    }
}
