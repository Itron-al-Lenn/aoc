use advent_of_utils::{AocOption, Solution};
use lib::parser::by_line_and_word_as_int;

pub struct Day02;

impl Solution for Day02 {
    fn part1(&self, input: String) -> AocOption {
        let parsed_input = by_line_and_word_as_int(input);
        let filtered_input = parsed_input.iter().filter(|v| safe(v));
        filtered_input.count().try_into().unwrap_or(-1).into()
    }

    fn part2(&self, input: String) -> AocOption {
        let parsed_input = by_line_and_word_as_int(input);
        let errors = parsed_input.iter().filter(|v| skip_one(v));
        errors.count().try_into().unwrap_or(-1).into()
    }
}

fn safe(input: &[i64]) -> bool {
    if input.len() <= 1 {
        return true;
    }

    let mut ascending = true;
    let mut descending = true;

    for window in input.windows(2) {
        let diff = window[1] - window[0];

        if diff >= 4 || diff <= -4 {
            return false;
        }

        if window[1] <= window[0] {
            ascending = false;
        }
        if window[1] >= window[0] {
            descending = false;
        }

        if !ascending && !descending {
            return false;
        }
    }

    true
}

fn skip_one(input: &[i64]) -> bool {
    if input.len() <= 1 || safe(input) {
        return true;
    }

    let mut temp = Vec::with_capacity(input.len() - 1);

    for skip_index in 0..input.len() {
        temp.clear();
        temp.extend(input.iter().enumerate().filter_map(|(i, &v)| {
            if i != skip_index {
                Some(v)
            } else {
                None
            }
        }));

        if safe(&temp) {
            return true;
        }
    }

    false
}
