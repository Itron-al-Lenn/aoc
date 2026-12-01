use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap, HashSet},
    fmt::Display,
    ops::Add,
};

use advent_of_utils::{AocOption, Solution};

const TEST: bool = false;

const LENGTH: usize = match TEST {
    true => 6,
    false => 70,
};
const BYTES: usize = match TEST {
    true => 12,
    false => 1024,
};

pub struct Day18;

impl Solution for Day18 {
    fn part1(&self, input: String) -> AocOption {
        let map = get_map(&input);
        let (res, _) = a_star(&map);
        res.into()
    }
    fn part2(&self, input: String) -> AocOption {
        let map = get_map(&input);
        let coords_vec: Vec<Coords> = input
            .lines()
            .map(|line| -> Coords {
                line.split_once(',')
                    .map(|(c1, c2)| Coords {
                        x: c1.parse::<usize>().unwrap(),
                        y: c2.parse::<usize>().unwrap(),
                    })
                    .unwrap()
            })
            .collect();

        let mut lowerbound = BYTES;
        let mut upperbound = coords_vec.len() - 1;

        while lowerbound < upperbound {
            let mid = lowerbound + (upperbound - lowerbound) / 2;

            let mut test_map = map.clone(); //
            coords_vec[..mid].into_iter().for_each(|coords| {
                test_map.insert(*coords, false);
            });
            let (res, _) = a_star(&test_map);

            if res == u32::MAX {
                upperbound = mid;
            } else {
                lowerbound = mid + 1;
            }
        }
        coords_vec[lowerbound - 1].to_string().into()
    }
}

type Map = HashMap<Coords, bool>;

#[derive(Debug, Default, Clone, Copy, Eq, Hash, PartialEq)]
struct Coords {
    pub x: usize,
    pub y: usize,
}

impl Add<(i32, i32)> for Coords {
    type Output = Coords;
    fn add(self, rhs: (i32, i32)) -> Self::Output {
        let x = (self.x as i32 + rhs.0).try_into().unwrap();
        let y = (self.y as i32 + rhs.1).try_into().unwrap();
        Self { x, y }
    }
}

impl Coords {
    pub fn end() -> Self {
        Self {
            x: LENGTH,
            y: LENGTH,
        }
    }

    pub fn next_coords(&self, grid: &Map) -> Vec<Coords> {
        let possible_moves = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let mut valid_coords = Vec::new();

        for movement in possible_moves {
            if let Some(new_coords) = self.try_add_movement(movement) {
                if new_coords.x <= LENGTH
                    && new_coords.y <= LENGTH
                    && *grid.get(&new_coords).unwrap_or(&false)
                {
                    valid_coords.push(new_coords);
                }
            }
        }

        valid_coords
    }

    fn try_add_movement(&self, (dx, dy): (i32, i32)) -> Option<Coords> {
        let new_x = if dx < 0 {
            self.x.checked_sub(dx.abs() as usize)
        } else {
            self.x.checked_add(dx as usize)
        }?;

        let new_y = if dy < 0 {
            self.y.checked_sub(dy.abs() as usize)
        } else {
            self.y.checked_add(dy as usize)
        }?;

        Some(Coords { x: new_x, y: new_y })
    }
}

impl Display for Coords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

fn get_map(input: &str) -> Map {
    let mut map: HashMap<Coords, bool> = HashMap::new();

    for x in 0..=LENGTH {
        for y in 0..=LENGTH {
            map.insert(Coords { x, y }, true);
        }
    }

    let obstacles: Vec<_> = input
        .lines()
        .map(|line| -> Coords {
            line.split_once(',')
                .map(|(c1, c2)| Coords {
                    x: c1.parse::<usize>().unwrap(),
                    y: c2.parse::<usize>().unwrap(),
                })
                .unwrap()
        })
        .take(BYTES)
        .collect();

    for k in obstacles {
        map.insert(k, false);
    }

    map
}

#[derive(Eq, PartialEq, Clone, Copy)]
struct Node {
    coords: Coords,
    f_score: u32,
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reverse ordering for min-heap behavior
        other.f_score.cmp(&self.f_score)
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn manhattan_distance(from: &Coords) -> u32 {
    let dx = LENGTH - from.x;
    let dy = LENGTH - from.y;
    (dx + dy) as u32
}

fn a_star(grid: &Map) -> (u32, HashMap<Coords, Coords>) {
    let start = Coords::default();

    let mut queue = BinaryHeap::new();
    let mut g_score = HashMap::new();
    let mut prev = HashMap::new();
    let mut visited = HashSet::new();

    g_score.insert(start, 0);
    let start_f = manhattan_distance(&start);
    queue.push(Node {
        coords: start,
        f_score: start_f,
    });

    while let Some(Node {
        coords: current, ..
    }) = queue.pop()
    {
        if visited.contains(&current) {
            continue;
        }
        visited.insert(current);

        if current == Coords::end() {
            return (g_score[&current], prev);
        }
        for next_coord in current.next_coords(grid) {
            let tentative_g_score = g_score[&current] + 1;

            if tentative_g_score < g_score.get(&next_coord).copied().unwrap_or(u32::MAX) {
                prev.insert(next_coord, current);
                g_score.insert(next_coord, tentative_g_score);

                let f_score = tentative_g_score + manhattan_distance(&next_coord);
                queue.push(Node {
                    coords: next_coord,
                    f_score,
                });
            }
        }
    }
    (u32::MAX, HashMap::default())
}
