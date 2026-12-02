use advent_of_utils::{AocOption, Solution};
use lib::parser::Parse;

pub struct Day02;

impl Solution for Day02 {
    fn part1(&self, input: String) -> AocOption {
        let program = input.trim().by_char().into_iter();
        let mut current = 'r';
        let mut total_steps = 0;
        for next in program {
            total_steps += distance(current, next);
            current = next;
        }
        AocOption::Int(total_steps)
    }

    fn part2(&self, input: String) -> AocOption {
        let mut program = input.trim().by_char();
        program.sort_by_key(|a| sort_order(*a));
        let mut current = 'r';
        let mut total_steps = 0;
        for next in program {
            total_steps += distance(current, next);
            current = next;
        }
        AocOption::Int(total_steps)
    }
}

fn sort_order(c: char) -> usize {
    match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        c => panic!("{c}"),
    }
}

fn index(c: char) -> i64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        c => panic!("{c}"),
    }
}

fn distance(current: char, next: char) -> i64 {
    let current_index = index(current);
    let next_index = index(next);
    if next_index > current_index {
        next_index - current_index
    } else {
        6 - (current_index - next_index)
    }
}
