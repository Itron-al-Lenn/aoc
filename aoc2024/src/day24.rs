use advent_of_utils::{AocOption, Solution};
use itertools::Itertools;
use std::collections::HashMap;

pub struct Day24;

impl Solution for Day24 {
    fn part1(&self, input: String) -> AocOption {
        let (registers, instructions) = input.split_once("\n\n").unwrap();

        let mut reg: HashMap<&str, bool> = registers
            .lines()
            .map(|line| {
                let (key, v) = line.split_once(": ").unwrap();
                (key, v == "1")
            })
            .collect();

        let mut changed = true;
        while changed {
            changed = false;
            for line in instructions.lines() {
                if process_instruction(line, &mut reg) {
                    changed = true;
                }
            }
        }

        let mut result = 0u64;
        let z_wires: Vec<_> = reg
            .iter()
            .filter(|(&k, _)| k.starts_with('z'))
            .sorted_by_key(|(&k, _)| k)
            .rev()
            .collect();

        for (_, &value) in z_wires {
            result = (result << 1) | (value as u64);
        }

        result.try_into().unwrap()
    }
}

fn process_instruction<'a>(instruction: &'a str, registers: &mut HashMap<&'a str, bool>) -> bool {
    let parts: Vec<&str> = instruction.split(" -> ").collect();
    if parts.len() != 2 {
        return false;
    }

    let output = parts[1];
    let input_parts: Vec<&str> = parts[0].split(' ').collect();

    match input_parts.len() {
        3 => {
            // Binary operation
            if let (Some(&a), Some(&b)) =
                (registers.get(input_parts[0]), registers.get(input_parts[2]))
            {
                let result = match input_parts[1] {
                    "AND" => a && b,
                    "OR" => a || b,
                    "XOR" => a != b,
                    _ => return false,
                };

                if registers.get(output).copied() != Some(result) {
                    registers.insert(output, result);
                    return true;
                }
            }
        }
        _ => return false,
    }
    false
}
