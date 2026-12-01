use advent_of_utils::{AocOption, Solution};

pub struct Day07;

impl Solution for Day07 {
    fn part1(&self, input: String) -> AocOption {
        let parsed_input = input.lines().map(|line| -> Vec<u64> {
            line.split_whitespace()
                .map(|s| -> String { s.chars().filter(|c| c.is_ascii_digit()).collect() })
                .map(|s| s.parse().unwrap())
                .collect()
        });
        parsed_input
            .filter(|line| valid(line, line[0], line.len() - 1, false))
            .map(|line| -> u64 { line[0] })
            .sum::<u64>()
            .try_into()
            .unwrap_or_default()
    }

    fn part2(&self, input: String) -> AocOption {
        let parsed_input = input.lines().map(|line| -> Vec<u64> {
            line.split_whitespace()
                .map(|s| -> String { s.chars().filter(|c| c.is_ascii_digit()).collect() })
                .map(|s| s.parse().unwrap())
                .collect()
        });
        parsed_input
            .filter(|line| valid(line, line[0], line.len() - 1, true))
            .map(|line| -> u64 { line[0] })
            .sum::<u64>()
            .try_into()
            .unwrap_or_default()
    }
}

fn valid(terms: &[u64], test_value: u64, index: usize, concat: bool) -> bool {
    (test_value == 0)
        || (concat
            && test_value % next_power_of_ten(terms[index]) == terms[index]
            && valid(
                terms,
                test_value / next_power_of_ten(terms[index]),
                index - 1,
                concat,
            ))
        || (test_value % terms[index] == 0
            && valid(terms, test_value / terms[index], index - 1, concat))
        || (test_value >= terms[index]
            && valid(terms, test_value - terms[index], index - 1, concat))
}

fn next_power_of_ten(n: u64) -> u64 {
    let mut power = 10;

    while power <= n {
        power *= 10;
    }

    power
}
