use advent_of_utils::{AocOption, Solution};
use lib::parser::Parse;

pub struct Day03;

impl Solution for Day03 {
    fn part1(&self, input: String) -> AocOption {
        input
            .by_line()
            .as_digits()
            .into_iter()
            .map(|v| get_joltage::<2>(v))
            .sum::<i64>()
            .into()
    }

    fn part2(&self, input: String) -> AocOption {
        input
            .by_line()
            .as_digits()
            .into_iter()
            .map(|v| get_joltage::<12>(v))
            .sum::<i64>()
            .into()
    }
}

fn get_joltage<const D: usize>(v: Vec<i64>) -> i64 {
    let mut res = [0; D];
    let mut n_left = v.len();
    let mut iter = v.into_iter();
    loop {
        if let Some(n) = iter.next() {
            n_left = n_left - 1;
            for i in 0..D {
                if n_left < D - i - 1 {
                    continue;
                }
                if n > res[i] {
                    res[i] = n;
                    for j in (i + 1)..D {
                        res[j] = 0;
                    }
                    break;
                }
            }
        } else {
            break;
        }
    }
    let mut acc = 0;
    for r in res {
        acc = acc * 10 + r;
    }
    acc
}
