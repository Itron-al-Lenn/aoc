use std::collections::HashSet;

use advent_of_utils::{AocOption, Solution};
use lib::parser::Parse;

#[derive(Clone)]
pub struct Day06;

impl Solution for Day06 {
    fn part1(&self, input: String) -> AocOption {
        let parsed_input = input.by_char();
        let mut count = 3;
        for window in parsed_input.windows(4) {
            count += 1;
            if window.iter().copied().collect::<HashSet<char>>().len() == 4 {
                return count.into();
            }
        }

        println!("Didn't found the position");
        parsed_input.len().into()
    }

    fn part2(&self, input: String) -> AocOption {
        let parsed_input = input.by_char();
        let mut count = 13;
        for window in parsed_input.windows(14) {
            count += 1;
            if window.iter().collect::<HashSet<&char>>().len() == 14 {
                return count.into();
            }
        }

        println!("Didn't found the position");
        parsed_input.len().into()
    }
}
