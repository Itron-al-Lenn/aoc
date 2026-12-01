use std::collections::{HashMap, HashSet};

use advent_of_utils::{AocOption, Solution};

pub struct Day08;

impl Solution for Day08 {
    fn part1(&self, input: String) -> AocOption {
        let mut towers: HashMap<char, Vec<(usize, usize)>> = HashMap::new();
        let y_max = input.lines().count();
        let x_max = input.lines().next().unwrap().chars().count();

        input.lines().enumerate().for_each(|(y, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, c)| *c != '.')
                .for_each(|(x, c)| {
                    if let std::collections::hash_map::Entry::Vacant(e) = towers.entry(c) {
                        e.insert(vec![(x, y)]);
                    } else {
                        towers.get_mut(&c).unwrap().push((x, y));
                    }
                })
        });

        let mut anti_nodes: HashSet<(usize, usize)> = HashSet::new();

        for (_, spec_towers) in towers.iter() {
            for i in 0..spec_towers.len() {
                for j in (i + 1)..spec_towers.len() {
                    let (x1, y1) = spec_towers[i];
                    let (x2, y2) = spec_towers[j];

                    let dx = (x2 as i32) - (x1 as i32);
                    let dy = (y2 as i32) - (y1 as i32);

                    let anti_x1 = x1 as i32 - dx;
                    let anti_y1 = y1 as i32 - dy;

                    let anti_x2 = x2 as i32 + dx;
                    let anti_y2 = y2 as i32 + dy;

                    if anti_x1 >= 0
                        && anti_y1 >= 0
                        && (anti_x1 as usize) < x_max
                        && (anti_y1 as usize) < y_max
                    {
                        anti_nodes.insert((anti_x1 as usize, anti_y1 as usize));
                    }

                    if anti_x2 >= 0
                        && anti_y2 >= 0
                        && (anti_x2 as usize) < x_max
                        && (anti_y2 as usize) < y_max
                    {
                        anti_nodes.insert((anti_x2 as usize, anti_y2 as usize));
                    }
                }
            }
        }

        anti_nodes.len().into()
    }

    fn part2(&self, input: String) -> AocOption {
        let mut towers: HashMap<char, Vec<(usize, usize)>> = HashMap::new();
        let y_max: i32 = input.lines().count().try_into().unwrap();
        let x_max: i32 = input
            .lines()
            .next()
            .unwrap()
            .chars()
            .count()
            .try_into()
            .unwrap();

        input.lines().enumerate().for_each(|(y, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, c)| *c != '.')
                .for_each(|(x, c)| {
                    if let std::collections::hash_map::Entry::Vacant(e) = towers.entry(c) {
                        e.insert(vec![(x, y)]);
                    } else {
                        towers.get_mut(&c).unwrap().push((x, y));
                    }
                })
        });

        let mut anti_nodes: HashSet<(i32, i32)> = HashSet::new();

        for (_, spec_towers) in towers.iter() {
            for i in 0..spec_towers.len() {
                for j in (i + 1)..spec_towers.len() {
                    let (x1, y1) = spec_towers[i];
                    let (x2, y2) = spec_towers[j];

                    let dx = (x2 as i32) - (x1 as i32);
                    let dy = (y2 as i32) - (y1 as i32);

                    let mut anti_x = x1 as i32;
                    let mut anti_y = y1 as i32;
                    loop {
                        anti_nodes.insert((anti_x, anti_y));

                        anti_x -= dx;
                        anti_y -= dy;

                        if anti_x < 0 || anti_x >= x_max || anti_y < 0 || anti_y >= y_max {
                            break;
                        }
                    }

                    anti_x = x2 as i32;
                    anti_y = y2 as i32;
                    loop {
                        anti_nodes.insert((anti_x, anti_y));

                        anti_x += dx;
                        anti_y += dy;

                        if anti_x < 0 || anti_x >= x_max || anti_y < 0 || anti_y >= y_max {
                            break;
                        }
                    }
                }
            }
        }

        anti_nodes.len().into()
    }
}
