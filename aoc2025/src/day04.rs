use advent_of_utils::{AocOption, Solution};
use lib::parser::by_line_and_char;

pub struct Day04;

impl Solution for Day04 {
    fn part1(&self, input: String) -> AocOption {
        let map = by_line_and_char(input);
        let height = map.len();
        let width = map[0].len();
        let mut res = 0;
        for x in 0..width {
            for y in 0..height {
                let id = (x, y);
                if valid_cell(get_neighbours(&map, id)) && get_field_default(&map, id) == '@' {
                    res += 1;
                }
            }
        }
        res.into()
    }

    fn part2(&self, input: String) -> AocOption {
        let mut map = by_line_and_char(input);
        let height = map.len();
        let width = map[0].len();
        let mut res = 0;
        loop {
            let mut changed = false;
            for x in 0..width {
                for y in 0..height {
                    let id = (x, y);
                    if valid_cell(get_neighbours(&map, id)) && get_field_default(&map, id) == '@' {
                        map[y][x] = '.';
                        res += 1;
                        changed = true;
                    }
                }
            }

            if !changed {
                break;
            }
        }
        res.into()
    }
}

fn get_field(map: &Vec<Vec<char>>, id: (usize, usize)) -> Option<char> {
    map.get(id.1)?.get(id.0).copied()
}

fn get_field_default(map: &Vec<Vec<char>>, id: (usize, usize)) -> char {
    get_field(map, id).unwrap_or('.')
}

fn get_neighbours(map: &Vec<Vec<char>>, id: (usize, usize)) -> Vec<char> {
    let mut neighbours = Vec::new();
    for i in [-1, 0, 1] {
        for j in [-1, 0, 1] {
            if i == 0 && j == 0 {
                continue;
            }
            let field = if let Some(id0) = usize::checked_add_signed(id.0, i)
                && let Some(id1) = usize::checked_add_signed(id.1, j)
            {
                get_field_default(map, (id0, id1))
            } else {
                '.'
            };
            neighbours.push(field);
        }
    }
    neighbours
}

fn valid_cell(neighbours: Vec<char>) -> bool {
    neighbours
        .into_iter()
        .map(|c| match c {
            '.' => 0,
            '@' => 1,
            _ => unreachable!(),
        })
        .sum::<u8>()
        < 4
}
