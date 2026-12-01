use std::collections::HashSet;

use advent_of_utils::{AocOption, Solution};
use lib::parser::by_line;

#[derive(Clone)]
pub struct Day03;

impl Solution for Day03 {
    fn part1(&self, input: String) -> AocOption {
        let parsed_input = by_line(input);
        parsed_input
            .iter()
            .map(|line| {
                let mut bag1: HashSet<i32> = HashSet::new();
                let mut bag2: HashSet<i32> = HashSet::new();
                let half_point = line.len() / 2;
                for i in 0..half_point {
                    bag1.insert(item_to_priority(line.chars().nth(i)));
                    bag2.insert(item_to_priority(line.chars().nth(half_point + i)));
                }
                bag1.intersection(&bag2).sum::<i32>()
            })
            .sum::<i32>()
            .into()
    }

    fn part2(&self, input: String) -> AocOption {
        let parsed_input = by_line(input);
        let bags: Vec<HashSet<i32>> = parsed_input
            .iter()
            .map(|line| {
                line.chars()
                    .map(|item| item_to_priority(Some(item)))
                    .collect::<HashSet<i32>>()
            })
            .collect();
        let groups = bags.chunks(3);
        groups
            .map(|group| -> i32 {
                *group[0]
                    .intersection(&group[1])
                    .find(|x| group[2].contains(x))
                    .unwrap_or(&0)
            })
            .sum::<i32>()
            .into()
    }
}

pub fn item_to_priority(item: Option<char>) -> i32 {
    let unwraped_item = item.unwrap_or('-');
    match unwraped_item as i32 {
        item if item > 96 => item - 96,
        item if item > 64 => item - 64 + 26,
        _ => 0,
    }
}
