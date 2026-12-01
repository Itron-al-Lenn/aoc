use advent_of_utils::{AocOption, Solution};
use lib::parser::{by_line_and_char, by_line_and_word};

pub struct Day06;

impl Solution for Day06 {
    fn part1(&self, input: String) -> AocOption {
        let mut input = by_line_and_word(input);
        let operators = input.pop().unwrap();
        let input: Vec<Vec<i64>> = input
            .into_iter()
            .map(|l| {
                l.into_iter()
                    .filter_map(|s| s.trim().parse().ok())
                    .collect()
            })
            .collect();

        let mut operands: Vec<Vec<i64>> = (0..input[0].len())
            .map(|_| Vec::with_capacity(input.len()))
            .collect();

        for row in &input {
            for (col_idx, val) in row.iter().enumerate() {
                operands[col_idx].push(*val);
            }
        }

        let mut total = 0;
        for (n, operator) in operators.iter().enumerate() {
            total += match operator.as_str() {
                "+" => operands[n].iter().sum::<i64>(),
                "*" => operands[n].iter().product::<i64>(),
                op => panic!("Don't know {op} operator"),
            };
        }
        total.into()
    }

    fn part2(&self, input: String) -> AocOption {
        let mut input = by_line_and_char(input);
        let operators_raw = input.pop().unwrap();
        let mut operators: Vec<char> = Vec::new();
        let mut operands: Vec<Vec<i64>> = Vec::new();
        let mut numbers: Vec<i64> = Vec::new();

        for n in (0..input[0].len()).rev() {
            let mut sn = String::new();
            for line in &input {
                sn.push(line[n]);
            }
            if let Some(n) = sn.trim().parse().ok() {
                numbers.push(n);
            }
            let op = operators_raw[n];
            if !op.is_whitespace() {
                operators.push(op);
                operands.push(numbers.clone());
                numbers = Vec::new();
            }
        }

        let mut total = 0;
        for (n, operator) in operators.iter().enumerate() {
            total += match operator {
                '+' => operands[n].iter().sum::<i64>(),
                '*' => operands[n].iter().product::<i64>(),
                op => panic!("Don't know {op} operator"),
            };
        }
        total.into()
    }
}
