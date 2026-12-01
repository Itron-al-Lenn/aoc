use advent_of_utils::AocOption;
use advent_of_utils::Solution;

pub struct Day15;

impl Solution for Day15 {
    fn part1(&self, input: String) -> AocOption {
        let mut res = 0;
        let mut grid = vec![];

        // Split input into grid and directions
        let parts: Vec<&str> = input.split("\n\n").collect();
        let grid_block = parts[0];
        let directions = parts[1];

        for line in grid_block.split('\n').map(|x| x.trim()) {
            grid.push(line.chars().collect::<Vec<_>>());
        }

        let h = grid.len();
        let w = grid[0].len();
        let (mut px, mut py) = (0, 0);

        'outer: for i in 0..h {
            for j in 0..w {
                if grid[i][j] == '@' {
                    (px, py) = (i as i32, j as i32);
                    break 'outer;
                }
            }
        }

        for dir in directions
            .chars()
            .filter_map(|x| if x != '\n' { Some(x) } else { None })
        {
            let (dx, dy) = match dir {
                '^' => (-1, 0),
                '>' => (0, 1),
                'v' => (1, 0),
                '<' => (0, -1),
                _ => unreachable!(),
            };
            let (mut nextx, mut nexty) = ((px + dx) as usize, (py + dy) as usize);
            let mut encountered_obstacle = false;
            while grid[nextx][nexty] == 'O' {
                (nextx, nexty) = ((nextx as i32 + dx) as usize, (nexty as i32 + dy) as usize);
                encountered_obstacle = true;
            }
            if grid[nextx][nexty] == '.' {
                if encountered_obstacle {
                    grid[nextx][nexty] = 'O';
                    grid[(px + dx) as usize][(py + dy) as usize] = '@';
                } else {
                    grid[nextx][nexty] = '@';
                }
                grid[px as usize][py as usize] = '.';
                px += dx;
                py += dy;
            }
        }

        for i in 0..h {
            for j in 0..w {
                if grid[i][j] == 'O' {
                    res += 100 * i + j;
                }
            }
        }

        res.into()
    }

    fn part2(&self, input: String) -> AocOption {
        let mut res2 = 0;
        let mut grid = vec![];

        // Split input into grid and directions
        let parts: Vec<&str> = input.split("\n\n").collect();
        let grid_block = parts[0];
        let directions = parts[1];

        for line in grid_block.split('\n').map(|x| x.trim()) {
            grid.push(line.chars().collect::<Vec<_>>());
        }

        let mut grid2 = vec![];
        for line in grid.iter() {
            let mut line2 = vec![];
            for x in line {
                match x {
                    '#' => {
                        line2.push('#');
                        line2.push('#');
                    }
                    '@' => {
                        line2.push('@');
                        line2.push('.');
                    }
                    '.' => {
                        line2.push('.');
                        line2.push('.');
                    }
                    'O' => {
                        line2.push('[');
                        line2.push(']');
                    }
                    _ => unreachable!(),
                }
            }
            grid2.push(line2);
        }

        let h2 = grid2.len();
        let w2 = grid2[0].len();
        let (mut p2x, mut p2y) = (0, 0);

        'outer2: for i in 0..h2 {
            for j in 0..w2 {
                if grid2[i][j] == '@' {
                    (p2x, p2y) = (i as i32, j as i32);
                    break 'outer2;
                }
            }
        }

        for dir in directions
            .chars()
            .filter_map(|x| if x != '\n' { Some(x) } else { None })
        {
            let (dx, dy) = match dir {
                '^' => (-1, 0),
                '>' => (0, 1),
                'v' => (1, 0),
                '<' => (0, -1),
                _ => unreachable!(),
            };

            let mut blocks_to_be_moved = vec![];
            let valid = if dx != 0 {
                check_blocks_vert(&grid2, p2x, p2y, dx, dy, &mut blocks_to_be_moved)
            } else {
                check_blocks_hor(&grid2, p2x, p2y, dx, dy, &mut blocks_to_be_moved)
            };
            if !valid {
                continue;
            }

            blocks_to_be_moved.reverse();
            for (x, y) in blocks_to_be_moved {
                if grid2[x][y] != ']' {
                    grid2[x][y] = '.';
                }
                if grid2[x][y + 1] != '[' {
                    grid2[x][y + 1] = '.';
                }
                grid2[(x as i32 + dx) as usize][(y as i32 + dy) as usize] = '[';
                grid2[(x as i32 + dx) as usize][(y as i32 + dy + 1) as usize] = ']';
            }
            grid2[p2x as usize][p2y as usize] = '.';
            grid2[(p2x + dx) as usize][(p2y + dy) as usize] = '@';
            p2x += dx;
            p2y += dy;
        }

        for i in 0..h2 {
            for j in 0..w2 {
                if grid2[i][j] == '[' {
                    res2 += 100 * i + j;
                }
            }
        }

        res2.into()
    }
}

// Helper functions remain the same
fn check_blocks_vert(
    grid: &Vec<Vec<char>>,
    px: i32,
    py: i32,
    dx: i32,
    dy: i32,
    blocks: &mut Vec<(usize, usize)>,
) -> bool {
    let mut stack = vec![(px, py)];
    let mut visited = vec![];
    let mut valid = true;
    'stack: while let Some((px, py)) = stack.pop() {
        if visited.contains(&(px, py)) {
            continue;
        }
        visited.push((px, py));
        let (nextx, nexty) = ((px + dx) as usize, (py + dy) as usize);
        match grid[nextx][nexty] {
            '#' => {
                valid = false;
                break 'stack;
            }
            '.' => (),
            ']' => {
                blocks.push((nextx, nexty - 1));
                stack.push((nextx as i32, nexty as i32 - 1));
                stack.push((nextx as i32, nexty as i32));
            }
            '[' => {
                blocks.push((nextx, nexty));
                stack.push((nextx as i32, nexty as i32 + 1));
                stack.push((nextx as i32, nexty as i32));
            }
            _ => unreachable!(),
        }
    }
    valid
}

fn check_blocks_hor(
    grid: &Vec<Vec<char>>,
    px: i32,
    py: i32,
    dx: i32,
    dy: i32,
    blocks: &mut Vec<(usize, usize)>,
) -> bool {
    let mut stack = vec![(px, py)];
    let mut visited = vec![];
    let mut valid = true;
    'stack2: while let Some((px, py)) = stack.pop() {
        if visited.contains(&(px, py)) {
            continue;
        }
        visited.push((px, py));
        let (nextx, nexty) = ((px + dx) as usize, (py + dy) as usize);
        match grid[nextx][nexty] {
            '#' => {
                valid = false;
                break 'stack2;
            }
            '.' => (),
            ']' => {
                blocks.push((nextx, nexty - 1));
                stack.push((nextx as i32, nexty as i32 - 1));
            }
            '[' => {
                blocks.push((nextx, nexty));
                stack.push((nextx as i32, nexty as i32 + 1));
            }
            _ => unreachable!(),
        }
    }
    valid
}
