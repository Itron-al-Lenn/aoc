use advent_of_utils::{AocOption, Solution};
use lib::parser::Parse;

#[derive(Clone)]
pub struct Day04;

impl Solution for Day04 {
    fn part1(&self, input: String) -> AocOption {
        let parsed_input = input.by_line();
        let pairs = parsed_input.iter().map(|line| -> [[i32; 2]; 2] {
            std::array::from_fn(|i| {
                std::array::from_fn(|j| {
                    line.split(',')
                        .nth(i)
                        .unwrap_or("0-0")
                        .split('-')
                        .nth(j)
                        .unwrap_or("0")
                        .parse::<i32>()
                        .unwrap_or(0)
                })
            })
        });
        pairs
            .map(|pair| -> i32 {
                if (pair[0][0] <= pair[1][0] && pair[0][1] >= pair[1][1])
                    || (pair[0][0] >= pair[1][0] && pair[0][1] <= pair[1][1])
                {
                    return 1;
                };
                0
            })
            .sum::<i32>()
            .into()
    }

    fn part2(&self, input: String) -> AocOption {
        let parsed_input = input.by_line();
        let pairs = parsed_input.iter().map(|line| -> [[i32; 2]; 2] {
            std::array::from_fn(|i| {
                std::array::from_fn(|j| {
                    line.split(',')
                        .nth(i)
                        .unwrap_or("0-0")
                        .split('-')
                        .nth(j)
                        .unwrap_or("0")
                        .parse::<i32>()
                        .unwrap_or(0)
                })
            })
        });
        pairs
            .map(|pair| -> i32 {
                if pair[0][0] >= pair[1][0] && pair[0][0] <= pair[1][1]
                    || pair[0][1] >= pair[1][0] && pair[0][1] <= pair[1][1]
                    || pair[1][0] >= pair[0][0] && pair[1][0] <= pair[0][1]
                    || pair[1][1] >= pair[0][0] && pair[1][1] <= pair[0][1]
                {
                    return 1;
                };
                0
            })
            .sum::<i32>()
            .into()
    }
}
