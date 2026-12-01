use std::{
    collections::{HashMap, HashSet},
    ops::Add,
};

use advent_of_utils::{AocOption, Solution};
use lib::parser::by_line_and_char;

pub struct Day07;

impl Solution for Day07 {
    fn part1(&self, input: String) -> AocOption {
        let map = by_line_and_char(input);
        let start_x = map[0]
            .iter()
            .position(|c| *c == 'S')
            .expect("No start position");
        let mut memo = HashSet::new();
        count_splits(&map, start_x, 0, &mut memo).into()
    }

    fn part2(&self, input: String) -> AocOption {
        let map = by_line_and_char(input);
        let start_x = map[0]
            .iter()
            .position(|c| *c == 'S')
            .expect("No start position");
        let mut memo = HashMap::new();
        count_paths(&map, start_x, 0, &mut memo).add(1).into()
    }
}

fn count_splits(
    map: &Vec<Vec<char>>,
    x: usize,
    y: usize,
    memo: &mut HashSet<(usize, usize)>,
) -> usize {
    if y == map.len() || !memo.insert((x, y)) {
        return 0;
    }

    match map[y][x] {
        'S' | '.' => count_splits(map, x, y + 1, memo),
        '^' => 1 + count_splits(map, x - 1, y, memo) + count_splits(map, x + 1, y, memo),
        _ => unreachable!(),
    }
}

fn count_paths(
    map: &Vec<Vec<char>>,
    x: usize,
    y: usize,
    memo: &mut HashMap<(usize, usize), usize>,
) -> usize {
    if y == map.len() {
        return 0;
    }

    if let Some(&v) = memo.get(&(x, y)) {
        return v;
    }

    let result = match map[y][x] {
        'S' | '.' => count_paths(map, x, y + 1, memo),
        '^' => 1 + count_paths(map, x - 1, y, memo) + count_paths(map, x + 1, y, memo),
        _ => unreachable!(),
    };

    memo.insert((x, y), result);
    result
}
