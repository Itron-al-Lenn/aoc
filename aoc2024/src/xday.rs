use advent_of_utils::{AocOption, Solution};
use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap, HashSet},
    fmt::Display,
    ops::Add,
};

pub struct Day20;

impl Solution for Day20 {
    fn part1(&self, input: String) -> AocOption {
        let (start, end, map) = get_map(input);
        let (res, path_map) = a_star(&map, start, end);
        let path = get_path(path_map, end, res);
        let mut res = 0;
        for start in path.iter() {
            for end in path.iter().rev() {
                if start.0 < end.0
                    && (start.0 as i32 - end.0 as i32).unsigned_abs() > 100
                    && start.1.get_distance(end.1) == 2
                {
                    res += 1;
                }
            }
        }
        res.into()
    }
}

fn get_path(path_map: HashMap<Coords, Coords>, end: Coords, res: u32) -> Vec<(u32, Coords)> {
    let mut node = end;
    let mut path = Vec::new();
    let mut count = res;
    while count > 0 {
        path.push((count, node));
        node = path_map[&node];
        count -= 1;
    }
    path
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
    pub fn get_distance(&self, other: Coords) -> u32 {
        manhattan_distance(self, &other)
    }

    pub fn next_coords(&self, grid: &Map) -> Vec<Coords> {
        let possible_moves = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let mut valid_coords = Vec::new();

        for movement in possible_moves {
            if let Some(new_coords) = self.try_add_movement(movement) {
                if *grid.get(&new_coords).unwrap_or(&false) {
                    valid_coords.push(new_coords);
                }
            }
        }

        valid_coords
    }

    fn try_add_movement(&self, (dx, dy): (i32, i32)) -> Option<Coords> {
        let new_x = if dx < 0 {
            self.x.checked_sub(dx.unsigned_abs() as usize)
        } else {
            self.x.checked_add(dx as usize)
        }?;

        let new_y = if dy < 0 {
            self.y.checked_sub(dy.unsigned_abs() as usize)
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

fn get_map(input: String) -> (Coords, Coords, Map) {
    let mut start = Coords { x: 0, y: 0 };
    let mut end = Coords { x: 0, y: 0 };
    let mut map = Map::new();

    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            let coords = Coords { x, y };
            match c {
                'S' => {
                    start = coords;
                    map.insert(coords, true);
                }
                'E' => {
                    end = coords;
                    map.insert(coords, true);
                }
                '#' => {
                    map.insert(coords, false);
                }
                _ => {
                    map.insert(coords, true);
                }
            }
        }
    }

    (start, end, map)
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

fn manhattan_distance(from: &Coords, end: &Coords) -> u32 {
    let dx = (end.x as i32 - from.x as i32).unsigned_abs();
    let dy = (end.y as i32 - from.y as i32).unsigned_abs();
    dx + dy
}

fn a_star(grid: &Map, start: Coords, end: Coords) -> (u32, HashMap<Coords, Coords>) {
    let mut queue = BinaryHeap::new();
    let mut g_score = HashMap::new();
    let mut prev = HashMap::new();
    let mut visited = HashSet::new();

    g_score.insert(start, 0);
    let start_f = manhattan_distance(&start, &end);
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

        if current == end {
            return (g_score[&current], prev);
        }
        for next_coord in current.next_coords(grid) {
            let tentative_g_score = g_score[&current] + 1;

            if tentative_g_score < g_score.get(&next_coord).copied().unwrap_or(u32::MAX) {
                prev.insert(next_coord, current);
                g_score.insert(next_coord, tentative_g_score);

                let f_score = tentative_g_score + manhattan_distance(&next_coord, &end);
                queue.push(Node {
                    coords: next_coord,
                    f_score,
                });
            }
        }
    }
    (u32::MAX, HashMap::default())
}
