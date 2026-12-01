use std::collections::{HashMap, HashSet};

use advent_of_utils::{AocOption, Solution};
use lib::parser::by_line_and_empty_line;

pub struct Day05;

impl Solution for Day05 {
    fn part1(&self, input: String) -> AocOption {
        let parsed_input: Vec<Vec<String>> = by_line_and_empty_line(input);
        let mut rules: HashMap<i32, HashSet<i32>> = HashMap::new();
        for rule in parsed_input[0].iter() {
            let mut line = rule.split('|').map(|v| -> i32 { v.parse().unwrap() });
            let value = line.next().unwrap();
            let key = line.next().unwrap();
            let set = rules.entry(key).or_default();
            set.insert(value);
        }
        let pages: Vec<Vec<i32>> = parsed_input[1]
            .iter()
            .map(|s| -> Vec<i32> {
                s.split(',')
                    .map(|v| -> i32 { v.parse().unwrap() })
                    .collect()
            })
            .collect();
        let allowed_pages: Vec<&Vec<i32>> = pages
            .iter()
            .filter(|&pages| check_rules(pages, &rules))
            .collect();
        let middle_pages: Vec<i32> = allowed_pages
            .iter()
            .map(|vec| -> i32 { vec[vec.len() / 2] })
            .collect();

        middle_pages.iter().sum::<i32>().into()
    }

    fn part2(&self, input: String) -> AocOption {
        let parsed_input: Vec<Vec<String>> = by_line_and_empty_line(input);
        let mut rules: HashMap<i32, HashSet<i32>> = HashMap::new();
        for rule in parsed_input[0].iter() {
            let mut line = rule.split('|').map(|v| -> i32 { v.parse().unwrap() });
            let value = line.next().unwrap();
            let key = line.next().unwrap();
            let set = rules.entry(key).or_default();
            set.insert(value);
        }
        let pages: Vec<Vec<i32>> = parsed_input[1]
            .iter()
            .map(|s| -> Vec<i32> {
                s.split(',')
                    .map(|v| -> i32 { v.parse().unwrap() })
                    .collect()
            })
            .collect();
        let fixed_pages: Vec<Vec<i32>> = pages
            .iter()
            .filter(|&pages| !check_rules(pages, &rules))
            .map(|pages| fix_pages(pages, &rules))
            .collect();
        let middle_pages: Vec<i32> = fixed_pages
            .iter()
            .map(|vec| -> i32 { vec[vec.len() / 2] })
            .collect();

        middle_pages.iter().sum::<i32>().into()
    }
}

fn check_rules(pages: &Vec<i32>, rules: &HashMap<i32, HashSet<i32>>) -> bool {
    let mut disallowed_pages: HashSet<i32> = HashSet::new();
    for page in pages {
        if disallowed_pages.contains(page) {
            return false;
        } else if rules.contains_key(page) {
            disallowed_pages = disallowed_pages.union(&rules[page]).copied().collect();
        }
    }
    true
}

fn fix_pages(pages: &Vec<i32>, rules: &HashMap<i32, HashSet<i32>>) -> Vec<i32> {
    let mut nums = pages.clone();

    loop {
        let mut works = true;
        for (key, values) in rules {
            if let Some(pos_key) = nums.iter().position(|&x| x == *key) {
                for &value in values {
                    if let Some(pos_value) = nums.iter().position(|&x| x == value) {
                        if pos_value < pos_key {
                            works = false;
                            nums.swap(pos_key, pos_value);
                            break;
                        }
                    }
                }
                if !works {
                    break;
                }
            }
        }
        if works {
            break;
        }
    }

    nums
}
