use advent_of_utils::{AocOption, Solution};
use std::collections::{HashMap, HashSet};

pub struct Day12;

impl Solution for Day12 {
    fn part1(&self, input: String) -> AocOption {
        let parsed_input: Vec<Vec<char>> =
            input.lines().map(|line| line.chars().collect()).collect();
        let height = parsed_input.len();
        let width = parsed_input[0].len();

        let mut visited = HashSet::new();
        let mut regions: HashMap<(char, usize), (u32, u32)> = HashMap::new();
        let mut region_counter = 0;

        for y in 0..height {
            for x in 0..width {
                if !visited.contains(&(y, x)) {
                    let c = parsed_input[y][x];
                    let mut area = 0;
                    let mut perimeter = 0;
                    let mut stack = vec![(y, x)];
                    let mut region_positions = HashSet::new();

                    while let Some((cy, cx)) = stack.pop() {
                        if visited.contains(&(cy, cx)) {
                            continue;
                        }

                        visited.insert((cy, cx));
                        if parsed_input[cy][cx] == c {
                            area += 1;
                            region_positions.insert((cy, cx));

                            for (dy, dx) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                                let ny = (cy as i32 + dy) as usize;
                                let nx = (cx as i32 + dx) as usize;

                                if ny < height
                                    && nx < width
                                    && parsed_input[ny][nx] == c
                                    && !visited.contains(&(ny, nx))
                                {
                                    stack.push((ny, nx));
                                }
                            }
                        }
                    }

                    for &(py, px) in &region_positions {
                        let mut local_perimeter = 0;
                        for (dy, dx) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                            let ny = py as i32 + dy;
                            let nx = px as i32 + dx;

                            if ny < 0
                                || ny >= height as i32
                                || nx < 0
                                || nx >= width as i32
                                || parsed_input[ny as usize][nx as usize] != c
                            {
                                local_perimeter += 1;
                            }
                        }
                        perimeter += local_perimeter;
                    }

                    if area > 0 {
                        regions.insert((c, region_counter), (area, perimeter));
                        region_counter += 1;
                    }
                }
            }
        }

        regions.iter().map(|(_, (a, p))| a * p).sum::<u32>().into()
    }

    fn part2(&self, input: String) -> AocOption {
        let mut grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
        let width = grid[0].len();

        for row in &mut grid {
            row.insert(0, 'x');
            row.push('x');
        }
        grid.insert(0, vec!['x'; width + 2]);
        grid.push(vec!['x'; width + 2]);

        let height = grid.len();
        let width = grid[0].len();
        let mut visited = vec![vec![false; width]; height];
        let mut result = 0;

        let directions = [(-1, 0), (0, 1), (1, 0), (0, -1)];

        for i in 0..height {
            for j in 0..width {
                if visited[i][j] || grid[i][j] == 'x' {
                    continue;
                }

                let current_char = grid[i][j];
                let mut area = 0;
                let mut perimeter = Vec::new();
                let mut stack = vec![(i, j)];

                while let Some((x, y)) = stack.pop() {
                    if visited[x][y] {
                        continue;
                    }

                    visited[x][y] = true;
                    area += 1;

                    for (idx, (dx, dy)) in directions.iter().enumerate() {
                        let nx = (x as i32 + dx) as usize;
                        let ny = (y as i32 + dy) as usize;

                        if grid[nx][ny] == current_char {
                            stack.push((nx, ny));
                        } else if grid[nx][ny] != current_char {
                            if idx % 2 == 1 {
                                perimeter.push((idx, ny, nx));
                            } else {
                                perimeter.push((idx, nx, ny));
                            }
                        }
                    }
                }

                perimeter.sort();
                let mut line_count = 1;

                for i in 1..perimeter.len() {
                    if perimeter[i].0 != perimeter[i - 1].0 {
                        line_count += 1;
                        continue;
                    }
                    if perimeter[i].1.abs_diff(perimeter[i - 1].1)
                        + perimeter[i].2.abs_diff(perimeter[i - 1].2)
                        > 1
                    {
                        line_count += 1;
                    }
                }

                result += area * line_count;
            }
        }

        result.into()
    }
}
