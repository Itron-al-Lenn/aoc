use std::collections::HashSet;

use advent_of_utils::Solution;

pub struct Day25;

impl Solution for Day25 {
    fn part1(&self, input: String) -> advent_of_utils::AocOption {
        let mut keys = HashSet::new();
        let mut locks = HashSet::new();
        let mut res = 0;
        input.split("\n\n").for_each(|grid| {
            if grid.starts_with('.') {
                keys.insert(parser('.', grid));
            } else {
                locks.insert(parser('#', grid));
            }
        });
        for key in keys {
            'that: for lock in &locks {
                for i in 0..5 {
                    if key[i] < lock[i] {
                        continue 'that;
                    }
                }
                res += 1;
            }
        }
        res.into()
    }

    fn part2(&self, _input: String) -> advent_of_utils::AocOption {
        "Happy Santa!!!".into()
    }
}

fn parser(c: char, grid: &str) -> [u32; 5] {
    let mut code = [0, 0, 0, 0, 0];
    grid.lines().for_each(|line| {
        for (i, piece) in line.chars().enumerate() {
            if piece == c {
                code[i] += 1;
            }
        }
    });
    code
}
