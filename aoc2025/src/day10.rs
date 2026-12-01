use advent_of_utils::{AocOption, Solution};
use rayon::prelude::*;

pub struct Day10;

impl Solution for Day10 {
    fn part1(&self, input: String) -> AocOption {
        input
            .lines()
            .map(|s| parse_input(s))
            .map(|(g, b, _)| find_fewest_presses(g, b))
            .sum::<usize>()
            .into()
    }

    fn part2(&self, input: String) -> AocOption {
        input
            .par_lines()
            .map(|s| parse_input(s))
            .map(|(_, b, j)| find_fewest_joltage(j, b))
            .sum::<usize>()
            .into()
    }
}

fn parse_input(input: &str) -> (Vec<bool>, Vec<Vec<usize>>, Vec<u16>) {
    let (goal_str, input) = input.split_once("] ").expect("Malformed input: no '] '");
    let goal: Vec<bool> = goal_str
        .chars()
        .filter_map(|c| match c {
            '.' => Some(false),
            '#' => Some(true),
            _ => None,
        })
        .collect();
    let (buttons_str, joltage_str) = input.split_once(" {").expect("Malformed input: no ' {'");
    let buttons: Vec<Vec<usize>> = buttons_str
        .split_ascii_whitespace()
        .map(|p| {
            p.trim_matches(['(', ')'])
                .split(',')
                .map(|i| i.parse().expect("Non num"))
                .collect()
        })
        .collect();
    let joltage = joltage_str
        .trim_end_matches('}')
        .split(',')
        .map(|i| i.parse().expect("No number"))
        .collect();
    (goal, buttons, joltage)
}

fn apply_button(mut state: Vec<bool>, button: &[usize]) -> Vec<bool> {
    for n in button {
        state[*n] = !state[*n];
    }
    state
}

fn find_fewest_presses(goal: Vec<bool>, buttons: Vec<Vec<usize>>) -> usize {
    fn helper(state: (Vec<bool>, usize), buttons: &[Vec<usize>]) -> Vec<(Vec<bool>, usize)> {
        if let Some((button, rest)) = buttons.split_first() {
            let mut results = Vec::new();

            results.extend(helper(state.clone(), rest));

            let new_state = (apply_button(state.0.clone(), button), state.1 + 1);
            results.extend(helper(new_state, rest));

            results
        } else {
            vec![state]
        }
    }

    helper((vec![false; goal.len()], 0), &buttons)
        .into_iter()
        .filter(|(state, _)| state == &goal)
        .map(|(_, presses)| presses)
        .min()
        .unwrap()
}

fn find_fewest_joltage(goal: Vec<u16>, buttons: Vec<Vec<usize>>) -> usize {
    use good_lp::*;

    let mut vars = variables!();
    let press_vars = (0..buttons.len())
        .map(|_| vars.add(variable().min(0).integer()))
        .collect::<Vec<_>>();

    let mut problem = highs(vars.minimise(press_vars.iter().sum::<Expression>()));
    let mut exprs = vec![0.into_expression(); goal.len()];
    for i in 0..buttons.len() {
        for &x in &buttons[i] {
            exprs[x] += press_vars[i];
        }
    }
    for (e, j) in exprs.into_iter().zip(goal) {
        problem.add_constraint(e.eq(j as f64));
    }
    let sol = problem.solve().unwrap();
    press_vars.iter().map(|&v| sol.value(v)).sum::<f64>() as _
}
