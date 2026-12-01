use advent_of_utils::Solution;
use grid::*;
use itertools::Itertools;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use std::collections::HashMap;

pub struct Day20;

impl Solution for Day20 {
    fn part1(&self, input: String) -> advent_of_utils::AocOption {
        part1(&input, 100, 2).into()
    }

    fn part2(&self, input: String) -> advent_of_utils::AocOption {
        part1(&input, 100, 20).into()
    }
}
fn part1(input: &str, picoseconds_saved: usize, cheat_length: usize) -> usize {
    let (grid, start, end) = parse(input);

    // The problem is simpler than it appears because there are no branches.
    let mut path = HashMap::new();
    path.insert(start, 0);
    let mut position = start;
    let mut distance = 0;
    while position != end {
        // There should be only one '.' around us that hasn't been visited.
        let (row, col) = position;
        for neighbor in adjacencies4(row, col, grid.rows(), grid.cols(), 1) {
            if grid[neighbor] == '.' && !path.contains_key(&neighbor) {
                position = neighbor;
                distance += 1;
                continue;
            }
        }
        path.insert(position, distance);
    }

    path.par_iter()
        .map(|(position, d1)| {
            let (row, col) = *position;
            let neighbors = adjacencies(row, col, grid.rows(), grid.cols(), cheat_length);
            neighbors
                .into_iter()
                .filter(|neighbor| match path.get(neighbor) {
                    Some(&d2) => {
                        d2 > d1 + 2
                            && d2 - (d1 + manhattan_distance(position, neighbor))
                                >= picoseconds_saved
                    }
                    None => false,
                })
                .count()
        })
        .sum()
}

fn manhattan_distance(p1: &(usize, usize), p2: &(usize, usize)) -> usize {
    p1.0.abs_diff(p2.0) + p1.1.abs_diff(p2.1)
}

fn adjacencies4(
    row: usize,
    col: usize,
    rows: usize,
    cols: usize,
    delta: usize,
) -> Vec<(usize, usize)> {
    let mut adj = vec![];
    if delta <= row {
        adj.push((row - delta, col));
    }
    if row < rows - delta {
        adj.push((row + delta, col));
    }
    if delta <= col {
        adj.push((row, col - delta));
    }
    if col < cols - delta {
        adj.push((row, col + delta));
    }
    adj
}

fn adjacencies(
    row: usize,
    col: usize,
    rows: usize,
    cols: usize,
    delta: usize,
) -> Vec<(usize, usize)> {
    let mut adj = vec![];
    let row = row as i32;
    let col = col as i32;
    let rows = rows as i32;
    let cols = cols as i32;
    let delta = delta as i32;

    let top = 0.max(row - delta);
    let bottom = (rows - 1).min(row + delta);
    let left = 0.max(col - delta);
    let right = (cols - 1).min(col + delta);

    for i in top..=bottom {
        for j in left..=right {
            let distance = i.abs_diff(row) + j.abs_diff(col);
            if distance <= delta as u32 {
                adj.push((i as usize, j as usize));
            }
        }
    }

    adj.sort();
    adj
}

fn parse(input: &str) -> (Grid<char>, (usize, usize), (usize, usize)) {
    let mut grid = grid![];
    let mut start = (0, 0);
    let mut end = (0, 0);
    for (row, line) in input.lines().enumerate() {
        grid.push_row(
            line.chars()
                .enumerate()
                .map(|(col, c)| match c {
                    c @ ('#' | '.') => c,
                    'S' => {
                        start = (row, col);
                        '.'
                    }
                    'E' => {
                        end = (row, col);
                        '.'
                    }
                    _ => unreachable!(),
                })
                .collect_vec(),
        );
    }
    (grid, start, end)
}
