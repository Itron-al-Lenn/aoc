use advent_of_utils::{AocOption, Solution};
use lib::parser::Parse;
use regex::Regex;

pub struct Day03;

impl Solution for Day03 {
    fn part1(&self, input: String) -> AocOption {
        let mult_re = Regex::new(r"mul\(([0-9]+),([0-9]+)\)").unwrap();
        let parsed_input = input.by_line();

        let mut result = vec![];
        for line in parsed_input {
            for cap in mult_re.captures_iter(line.as_str()) {
                let res = cap[1].to_string().parse::<i32>().unwrap()
                    * cap[2].to_string().parse::<i32>().unwrap();
                result.push(res);
            }
        }
        result.iter().sum::<i32>().into()
    }

    fn part2(&self, input: String) -> AocOption {
        let mult_re = Regex::new(r"mul\([0-9]+,[0-9]+\)|do\(\)|don\'t\(\)").unwrap();
        let num_pattern = Regex::new(r"([0-9]+),([0-9]+)").unwrap();
        let parsed_input = input.by_line();

        let mut result = vec![];
        let mut enabled = true;
        for line in parsed_input {
            for cap in mult_re.captures_iter(line.as_str()) {
                let res = &cap[0];
                if res == "do()" {
                    enabled = true;
                } else if res == "don't()" {
                    enabled = false;
                } else if enabled {
                    let nums = num_pattern.captures(res).unwrap();
                    result.push({
                        nums[1].to_string().parse::<i32>().unwrap()
                            * nums[2].to_string().parse::<i32>().unwrap()
                    });
                }
            }
        }
        result.iter().sum::<i32>().into()
    }
}
