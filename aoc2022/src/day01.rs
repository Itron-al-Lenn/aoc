use advent_of_utils::{AocOption, Solution};
use lib::parser::{by_line, by_line_and_empty_line};

#[derive(Clone)]
pub struct Day01;

impl Solution for Day01 {
    fn part1(&self, input: String) -> AocOption {
        by_line_and_empty_line(input)
            .iter()
            .map(|group| {
                group
                    .iter()
                    .map(|line| line.parse::<i32>().unwrap_or(0))
                    .sum()
            })
            .max()
            .unwrap_or(0)
            .into()
    }

    fn part2(&self, input: String) -> AocOption {
        let parsed_input = by_line(input);
        let mut result = [0; 3];
        let mut count = 0;
        for line in parsed_input {
            match line.as_str() {
                "" => {
                    if count > result[0] {
                        result[2] = result[1];
                        result[1] = result[0];
                        result[0] = count;
                    } else if count > result[1] {
                        result[2] = result[1];
                        result[1] = count;
                    } else if count > result[2] {
                        result[2] = count;
                    }
                    count = 0;
                }
                number => count += number.parse::<i32>().unwrap_or(0),
            }
        }
        result.iter().sum::<i32>().into()
    }
}
