use std::collections::HashSet;

use advent_of_utils::{AocOption, Solution};
use lib::parser::by_line;

pub struct Day04;

impl Solution for Day04 {
    fn part1(&self, input: String) -> AocOption {
        let parsed_input: Vec<Vec<char>> =
            by_line(input).iter().map(|s| s.chars().collect()).collect();
        let result = find_word(parsed_input, "XMAS".to_string());
        result.len().into()
    }

    fn part2(&self, input: String) -> AocOption {
        let parsed_input: Vec<Vec<char>> =
            by_line(input).iter().map(|s| s.chars().collect()).collect();
        let result = find_cross(parsed_input);
        result.len().into()
    }
}

fn opposite(c: char) -> char {
    match c {
        'M' => 'S',
        'S' => 'M',
        _ => unreachable!(),
    }
}

fn find_cross(grid: Vec<Vec<char>>) -> Vec<(usize, usize)> {
    let height = grid.len() - 1;
    let width = grid[0].len() - 1;
    let mut word_chars: HashSet<char> = HashSet::new();
    word_chars.insert('M');
    word_chars.insert('S');
    let mut results = Vec::new();

    let directions_dr = [(1, 1), (-1, -1)];
    let directions_ur = [(-1, 1), (1, -1)];

    for i in 1..height {
        for j in 1..width {
            if grid[i][j] == 'A' {
                let mut found = true;
                for (di, dj) in directions_dr.iter() {
                    let first_char = grid[i + *di as usize][j + *dj as usize];
                    if !word_chars.contains(&first_char) {
                        found = false;
                        break;
                    }
                    let second_char = grid[i - *di as usize][j - *dj as usize];
                    if second_char != opposite(first_char) {
                        found = false;
                        break;
                    }
                }
                for (di, dj) in directions_ur.iter() {
                    let first_char = grid[i + *di as usize][j + *dj as usize];
                    if !word_chars.contains(&first_char) {
                        found = false;
                        break;
                    }
                    let second_char = grid[i - *di as usize][j - *dj as usize];
                    if second_char != opposite(first_char) {
                        found = false;
                        break;
                    }
                }
                if found {
                    results.push((i, j));
                }
            }
        }
    }
    results
}

fn find_word(grid: Vec<Vec<char>>, word: String) -> Vec<(usize, usize)> {
    let height = grid.len();
    let width = grid[0].len();
    let word_chars: Vec<char> = word.chars().collect();
    let mut results = Vec::new();

    let directions = [
        (0, 1),
        (1, 0),
        (1, 1),
        (-1, 1),
        (0, -1),
        (-1, 0),
        (-1, -1),
        (1, -1),
    ];

    for i in 0..height {
        for j in 0..width {
            for (di, dj) in directions.iter() {
                let mut found = true;
                for (k, v) in word_chars.iter().enumerate() {
                    let new_i = i as i32 + di * k as i32;
                    let new_j = j as i32 + dj * k as i32;

                    if new_i < 0
                        || new_i >= height as i32
                        || new_j < 0
                        || new_j >= width as i32
                        || grid[new_i as usize][new_j as usize] != *v
                    {
                        found = false;
                        break;
                    }
                }

                if found {
                    results.push((i, j));
                }
            }
        }
    }

    results
}
