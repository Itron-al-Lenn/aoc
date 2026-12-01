use advent_of_utils::{AocOption, Solution};
use std::collections::HashSet;

mod vis;

const PRINT: bool = false;

pub struct Day06;

impl Solution for Day06 {
    fn part1(&self, input: String) -> AocOption {
        let board: Vec<Vec<char>> = input
            .lines()
            .map(String::from)
            .map(|line| -> Vec<char> { line.chars().collect() })
            .collect();
        visited_cells(&board, PRINT).len().into()
    }

    fn part2(&self, input: String) -> AocOption {
        let mut board: Vec<Vec<char>> = input
            .lines()
            .map(String::from)
            .map(|line| -> Vec<char> { line.chars().collect() })
            .collect();
        let field: (usize, usize) = find_start(&board);
        let mut count = 0;

        for (y, x) in visited_cells(&board, false) {
            run_alteration(field, &mut board, (y, x), &mut count)
        }

        count.into()
    }
}

#[derive(Copy, Clone, Eq, Hash, PartialEq)]
enum Dirs {
    Up,
    Right,
    Down,
    Left,
}

impl Dirs {
    pub fn next(&mut self) {
        *self = match self {
            Self::Up => Self::Right,
            Self::Right => Self::Down,
            Self::Down => Self::Left,
            Self::Left => Self::Up,
        }
    }
}

fn run_alteration(
    mut field: (usize, usize),
    board: &mut Vec<Vec<char>>,
    alternation: (usize, usize),
    count: &mut i32,
) {
    let mut visited_fields: HashSet<((usize, usize), Dirs)> = HashSet::new();
    let mut direction = Dirs::Up;
    board[alternation.0][alternation.1] = '#';

    let mut finished = false;
    while !finished {
        visited_fields.insert((field, direction));
        match get_next_position(field, direction) {
            Some(next_pos) if visited_fields.contains(&(next_pos, direction)) => {
                *count += 1;
                finished = true;
                continue;
            }
            Some(next_pos) => {
                if next_pos.0 >= board.len() || next_pos.1 >= board[0].len() {
                    finished = true;
                    continue;
                }

                if board[next_pos.0][next_pos.1] == '#' {
                    direction.next();
                } else {
                    field = next_pos;
                }
            }
            None => {
                finished = true;
            }
        }
    }
    board[alternation.0][alternation.1] = '.';
}

fn visited_cells(board: &Vec<Vec<char>>, print: bool) -> HashSet<(usize, usize)> {
    let mut visited_fields: HashSet<(usize, usize)> = HashSet::new();
    let mut direction = Dirs::Up;
    let mut field: (usize, usize) = find_start(board);
    let mut frame_number = 0;

    let mut printer = if print {
        Some(vis::BoardPrinter::new(board[0].len(), board.len()))
    } else {
        None
    };

    let mut finished = false;
    while !finished {
        if print {
            if let Some(printer) = &mut printer {
                printer.print_board(board, &visited_fields, field, &direction, frame_number);
                frame_number += 1;
            }
        }

        visited_fields.insert(field);
        match get_next_position(field, direction) {
            Some(next_pos) => {
                if next_pos.0 >= board.len() || next_pos.1 >= board[0].len() {
                    finished = true;
                    continue;
                }

                if board[next_pos.0][next_pos.1] == '#' {
                    direction.next();
                } else {
                    field = next_pos;
                }
            }
            None => {
                finished = true;
            }
        }
    }
    visited_fields
}

fn get_next_position(field: (usize, usize), direction: Dirs) -> Option<(usize, usize)> {
    match direction {
        Dirs::Up if field.0 > 0 => Some((field.0 - 1, field.1)),
        Dirs::Down => Some((field.0 + 1, field.1)),
        Dirs::Left if field.1 > 0 => Some((field.0, field.1 - 1)),
        Dirs::Right => Some((field.0, field.1 + 1)),
        _ => None,
    }
}

fn find_start(grid: &Vec<Vec<char>>) -> (usize, usize) {
    for (row, line) in grid.iter().enumerate() {
        for (col, ch) in line.iter().enumerate() {
            if *ch == '^' {
                return (row, col);
            }
        }
    }
    panic!("Start not found")
}
