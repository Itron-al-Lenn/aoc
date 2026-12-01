use std::collections::HashSet;

use advent_of_utils::{AocOption, Solution};

pub struct Day10;

impl Solution for Day10 {
    fn part1(&self, input: String) -> AocOption {
        let mut grid: Vec<Vec<(u32, i32)>> = input
            .lines()
            .map(|s| {
                s.chars()
                    .map(|c| -> (u32, i32) { (c.to_digit(10).unwrap_or(1), 0) })
                    .collect()
            })
            .collect();
        for x in 0..grid[0].len() {
            for y in 0..grid.len() {
                let start = Coords::new(x, y);
                if start.at(&grid).0 == 0 {
                    find_trailheads(&mut grid, start)
                }
            }
        }
        grid.iter()
            .flatten()
            .filter(|(height, _)| *height == 0)
            .map(|(_, count)| count)
            .sum::<i32>()
            .into()
    }

    fn part2(&self, input: String) -> AocOption {
        let mut grid: Vec<Vec<(u32, i32)>> = input
            .lines()
            .map(|s| {
                s.chars()
                    .map(|c| -> (u32, i32) { (c.to_digit(10).unwrap_or(1), 0) })
                    .collect()
            })
            .collect();
        for x in 0..grid[0].len() {
            for y in 0..grid.len() {
                let start = Coords::new(x, y);
                if start.at(&grid).0 == 0 {
                    take_step_2(&mut grid, 0, start, start);
                }
            }
        }
        grid.iter()
            .flatten()
            .filter(|(height, _)| *height == 0)
            .map(|(_, count)| count)
            .sum::<i32>()
            .into()
    }
}

#[derive(Hash, Clone, Copy, Eq, PartialEq)]
struct Coords {
    x: usize,
    y: usize,
}

impl Coords {
    pub fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    pub fn at<'a, T>(&self, grid: &'a Vec<Vec<T>>) -> &'a T {
        &grid[self.y][self.x]
    }
    pub fn at_mut<'a, T>(&self, grid: &'a mut Vec<Vec<T>>) -> &'a mut T {
        &mut grid[self.y][self.x]
    }

    pub fn left(&self) -> Option<Self> {
        if self.x == 0 {
            None
        } else {
            Some(Self {
                x: self.x - 1,
                y: self.y,
            })
        }
    }
    pub fn down(&self, max: usize) -> Option<Self> {
        if self.y == max {
            None
        } else {
            Some(Self {
                x: self.x,
                y: self.y + 1,
            })
        }
    }
    pub fn up(&self) -> Option<Self> {
        if self.y == 0 {
            None
        } else {
            Some(Self {
                x: self.x,
                y: self.y - 1,
            })
        }
    }
    pub fn right(&self, max: usize) -> Option<Self> {
        if self.x == max {
            None
        } else {
            Some(Self {
                x: self.x + 1,
                y: self.y,
            })
        }
    }
}

fn find_trailheads(grid: &mut Vec<Vec<(u32, i32)>>, start: Coords) {
    let mut visited_cells: HashSet<Coords> = HashSet::new();
    take_step(grid, &mut visited_cells, 0, start, start)
}

fn take_step(
    grid: &mut Vec<Vec<(u32, i32)>>,
    visited_cells: &mut HashSet<Coords>,
    value: u32,
    start: Coords,
    location: Coords,
) {
    if location.at(grid).0 != value {
        return;
    }
    if !visited_cells.insert(location) {
        return;
    };
    if location.at(grid).0 == 9 {
        start.at_mut(grid).1 += 1;
        return;
    }
    if let Some(left) = location.left() {
        take_step(grid, visited_cells, value + 1, start, left)
    };
    if let Some(right) = location.right(grid[0].len() - 1) {
        take_step(grid, visited_cells, value + 1, start, right)
    };
    if let Some(up) = location.up() {
        take_step(grid, visited_cells, value + 1, start, up)
    };
    if let Some(down) = location.down(grid.len() - 1) {
        take_step(grid, visited_cells, value + 1, start, down)
    };
}

fn take_step_2(grid: &mut Vec<Vec<(u32, i32)>>, value: u32, start: Coords, location: Coords) {
    if location.at(grid).0 != value {
        return;
    }

    if location.at(grid).0 == 9 {
        start.at_mut(grid).1 += 1;
        return;
    }
    if let Some(left) = location.left() {
        take_step_2(grid, value + 1, start, left)
    };
    if let Some(right) = location.right(grid[0].len() - 1) {
        take_step_2(grid, value + 1, start, right)
    };
    if let Some(up) = location.up() {
        take_step_2(grid, value + 1, start, up)
    };
    if let Some(down) = location.down(grid.len() - 1) {
        take_step_2(grid, value + 1, start, down)
    };
}
