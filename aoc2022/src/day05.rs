use advent_of_utils::{AocOption, Solution};
use lib::parser::by_line_and_empty_line;

#[derive(Clone)]
pub struct Day05;

impl Solution for Day05 {
    fn part1(&self, input: String) -> AocOption {
        let parsed_input = by_line_and_empty_line(input);
        let mut boxes: Vec<Vec<char>> = (0..=9)
            .map(|i| {
                parsed_input[0]
                    .iter()
                    .filter_map(|line| -> Option<char> { line.chars().nth(1 + 4 * i) })
                    .filter(|c| c.is_ascii_alphabetic())
                    .rev()
                    .collect()
            })
            .collect();

        let instructions: Vec<Vec<usize>> = parsed_input[1]
            .iter()
            .map(|line| -> Vec<usize> {
                line.split_whitespace()
                    .filter(|word| -> bool { word.chars().next().unwrap_or('a').is_ascii_digit() })
                    .map(|num: &str| -> usize {
                        num.parse::<usize>()
                            .expect("Failed to get a number from instructions")
                    })
                    .collect()
            })
            .collect();

        for instruction in instructions {
            for _ in 0..instruction[0] {
                let cargo: Option<char> = boxes[instruction[1] - 1].pop();
                if let Some(c) = cargo {
                    boxes[instruction[2] - 1].push(c);
                }
            }
        }

        boxes
            .iter_mut()
            .filter_map(|stack| -> Option<char> { stack.pop() })
            .collect::<String>()
            .into()
    }

    fn part2(&self, input: String) -> AocOption {
        let parsed_input = by_line_and_empty_line(input);
        let mut boxes: Vec<Vec<char>> = (0..=9)
            .map(|i| {
                parsed_input[0]
                    .iter()
                    .filter_map(|line| -> Option<char> { line.chars().nth(1 + 4 * i) })
                    .filter(|c| c.is_ascii_alphabetic())
                    .rev()
                    .collect()
            })
            .collect();

        let instructions: Vec<Vec<usize>> = parsed_input[1]
            .iter()
            .map(|line| -> Vec<usize> {
                line.split_whitespace()
                    .filter(|word| -> bool { word.chars().next().unwrap_or('a').is_ascii_digit() })
                    .map(|num: &str| -> usize {
                        num.parse::<usize>()
                            .expect("Failed to get a number from instructions")
                    })
                    .collect()
            })
            .collect();

        for instruction in instructions {
            let (count, from, to) = (instruction[0], instruction[1], instruction[2]);

            let mut cargo = {
                let from_box = &mut boxes[from - 1];
                from_box.split_off(from_box.len().saturating_sub(count))
            };

            boxes[to - 1].append(&mut cargo);
        }

        boxes
            .iter_mut()
            .filter_map(|stack| -> Option<char> { stack.pop() })
            .collect::<String>()
            .into()
    }
}
