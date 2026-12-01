use advent_of_utils::{AocOption, Solution};
use lib::parser::by_line_and_char_as_int;

#[derive(Clone)]
pub struct Day08;

impl Solution for Day08 {
    fn part1(&self, input: String) -> AocOption {
        let parsed_input = by_line_and_char_as_int(input);
        let mut pair_grid: Vec<Vec<(bool, i64)>> = parsed_input
            .iter()
            .map(|c| -> Vec<(bool, i64)> {
                c.iter()
                    .map(|height| -> (bool, i64) { (false, *height) })
                    .collect()
            })
            .collect();
        for i in 0..pair_grid.len() {
            for j in 0..pair_grid[0].len() {
                check_visibility(&mut pair_grid, i, j);
            }
        }

        pair_grid
            .iter()
            .flatten()
            .filter(|(seen, _)| *seen)
            .count()
            .into()
    }

    fn part2(&self, input: String) -> AocOption {
        let parsed_input = by_line_and_char_as_int(input);
        let mut pair_grid: Vec<Vec<(i64, i64)>> = parsed_input
            .iter()
            .map(|c| -> Vec<(i64, i64)> {
                c.iter()
                    .map(|height| -> (i64, i64) { (1, *height) })
                    .collect()
            })
            .collect();

        for i in 0..pair_grid.len() {
            for j in 0..pair_grid[0].len() {
                check_visibel_tree(&mut pair_grid, i, j);
            }
        }

        pair_grid
            .iter()
            .flatten()
            .map(|(score, _)| -> i64 { *score })
            .max()
            .unwrap_or(0)
            .into()
    }
}

fn check_visibility(grid: &mut [Vec<(bool, i64)>], i: usize, j: usize) {
    let (mut visible, height) = grid[i][j];

    if !visible {
        let mut broken = false;
        for trees in grid.iter().take(i) {
            if trees[j].1 >= height {
                broken = true;
                break;
            }
        }
        if !broken {
            visible = true;
        }
    }

    if !visible {
        let mut broken = false;
        for trees in grid.iter().skip(i + 1) {
            if trees[j].1 >= height {
                broken = true;
                break;
            }
        }
        if !broken {
            visible = true;
        }
    }

    if !visible {
        let mut broken = false;
        for tree in grid[i].iter().take(j) {
            if tree.1 >= height {
                broken = true;
                break;
            }
        }
        if !broken {
            visible = true;
        }
    }

    if !visible {
        let mut broken = false;
        for tree in grid[i].iter().skip(j + 1) {
            if tree.1 >= height {
                broken = true;
                break;
            }
        }
        if !broken {
            visible = true;
        }
    }

    grid[i][j] = (visible, height);
}

fn check_visibel_tree(grid: &mut [Vec<(i64, i64)>], i: usize, j: usize) {
    let (mut visible_trees, height) = grid[i][j];

    let mut count = 0;

    for trees in grid.iter().take(i).rev() {
        count += 1;
        if trees[j].1 >= height {
            break;
        }
    }

    visible_trees *= count;

    count = 0;

    for trees in grid.iter().skip(i + 1) {
        count += 1;
        if trees[j].1 >= height {
            break;
        }
    }

    visible_trees *= count;

    count = 0;

    for tree in grid[i].iter().take(j).rev() {
        count += 1;
        if tree.1 >= height {
            break;
        }
    }

    visible_trees *= count;

    count = 0;

    for tree in grid[i].iter().skip(j + 1) {
        count += 1;
        if tree.1 >= height {
            break;
        }
    }

    visible_trees *= count;

    grid[i][j] = (visible_trees, height)
}
