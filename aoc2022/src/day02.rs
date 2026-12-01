use advent_of_utils::{AocOption, Solution};
use lib::parser::by_line;

#[derive(Clone)]
pub struct Day02;

impl Solution for Day02 {
    fn part1(&self, input: String) -> AocOption {
        let parsed_input = by_line(input);
        parsed_input
            .iter()
            .map(|line| {
                let mut result = 0;
                let enemy = line.chars().next().unwrap_or('A');
                let you = line.chars().nth(2).unwrap_or('A');
                match you {
                    'X' => result += 1,
                    'Y' => result += 2,
                    'Z' => result += 3,
                    _ => (),
                }
                match enemy {
                    'A' => match you {
                        'X' => result += 3,
                        'Y' => result += 6,
                        'Z' => result += 0,
                        _ => (),
                    },

                    'B' => match you {
                        'X' => result += 0,
                        'Y' => result += 3,
                        'Z' => result += 6,
                        _ => (),
                    },

                    'C' => match you {
                        'X' => result += 6,
                        'Y' => result += 0,
                        'Z' => result += 3,
                        _ => (),
                    },

                    _ => (),
                };
                result
            })
            .sum::<i32>()
            .into()
    }

    fn part2(&self, input: String) -> AocOption {
        let parsed_input = by_line(input);
        parsed_input
            .iter()
            .map(|line| {
                let mut result = 0;
                let enemy = line.chars().next().unwrap_or('A');
                let you = line.chars().nth(2).unwrap_or('A');
                match you {
                    'X' => result += 0,
                    'Y' => result += 3,
                    'Z' => result += 6,
                    _ => (),
                }
                match enemy {
                    'A' => match you {
                        'X' => result += 3,
                        'Y' => result += 1,
                        'Z' => result += 2,
                        _ => (),
                    },

                    'B' => match you {
                        'X' => result += 1,
                        'Y' => result += 2,
                        'Z' => result += 3,
                        _ => (),
                    },

                    'C' => match you {
                        'X' => result += 2,
                        'Y' => result += 3,
                        'Z' => result += 1,
                        _ => (),
                    },
                    _ => (),
                };

                result
            })
            .sum::<i32>()
            .into()
    }
}
