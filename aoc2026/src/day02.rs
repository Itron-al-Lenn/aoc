use advent_of_utils::{AocOption, Solution};
use lib::parser::Parse;

pub struct Day02;

impl Solution for Day02 {
    fn part1(&self, input: String) -> AocOption {
        let program = input.trim().bytes();
        AocOption::Int(run(program))
    }

    fn part2(&self, input: String) -> AocOption {
        let mut program = input.trim().by_byte();
        program.sort_by_key(|a| sort_order(*a));
        AocOption::Int(run(program.into_iter()))
    }
}

#[inline]
fn run(program: impl Iterator<Item = u8>) -> i64 {
    let mut current = b'r';
    program
        .map(|next| -> i64 {
            let steps = distance(current, next);
            current = next;
            steps
        })
        .sum()
}

#[inline]
fn sort_order(c: u8) -> usize {
    match c {
        b'r' => 0,
        b'v' => 1,
        b'b' => 2,
        b'g' => 3,
        b'y' => 4,
        b'o' => 5,
        c => panic!("{c}"),
    }
}

#[inline]
fn index(c: u8) -> i64 {
    match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        c => panic!("{c}"),
    }
}

#[inline]
fn distance(current: u8, next: u8) -> i64 {
    let current_index = index(current);
    let next_index = index(next);
    if next_index > current_index {
        next_index - current_index
    } else {
        6 - (current_index - next_index)
    }
}
