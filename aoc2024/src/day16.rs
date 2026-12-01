use std::collections::{HashMap, HashSet};
use std::ops::Add;

use advent_of_utils::{AocOption, Solution};

const PRINT: bool = false;

pub struct Day16;

impl Solution for Day16 {
    fn part1(&self, input: String) -> AocOption {
        let grid = input.lines().map(|line| line.chars().collect()).collect();
        let (start, end) = find_s_and_e(&grid);
        let (dist, path) = djikstra(start, end, &grid);
        print_path(start, end, &grid, path);
        dist.into()
    }

    fn part2(&self, input: String) -> AocOption {
        let grid = input.lines().map(|line| line.chars().collect()).collect();
        let (start, end) = find_s_and_e(&grid);
        let paths = djikstra_all_paths(start, end, &grid);
        let visited = get_all_visited_cells(start, end, paths);
        visited.len().into()
    }
}

#[derive(Default, Clone, Copy, Eq, Hash, PartialEq)]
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
    pub fn is_set(&self) -> bool {
        self.x != 0 && self.y != 0
    }
}

#[derive(Hash, Eq, PartialEq, Clone, Copy)]
struct State {
    pub coords: Coords,
    pub dir: (i32, i32),
}

impl State {
    pub fn new(coords: Coords) -> Self {
        Self {
            coords,
            dir: (1, 0),
        }
    }

    pub fn next_states(&self, grid: &Grid) -> Vec<(State, u32)> {
        let mut states = Vec::new();
        for &new_dir in self.possible_directions() {
            let new_coords = self.coords + new_dir;
            if let Some(cell) = get_cell(grid, new_coords) {
                if cell != '#' {
                    let cost = if new_dir == self.dir { 1 } else { 1001 };

                    states.push((
                        State {
                            coords: new_coords,
                            dir: new_dir,
                        },
                        cost,
                    ));
                }
            }
        }
        states
    }

    fn possible_directions(&self) -> &[(i32, i32)] {
        match self.dir {
            (1, 0) => &[(1, 0), (0, 1), (0, -1)],
            (-1, 0) => &[(-1, 0), (0, 1), (0, -1)],
            (0, 1) => &[(0, 1), (1, 0), (-1, 0)],
            (0, -1) => &[(0, -1), (1, 0), (-1, 0)],
            _ => panic!("Invalid direction"),
        }
    }

    pub fn is_end(&self, end: Coords) -> bool {
        self.coords == end
    }
}

fn get_cell(grid: &Grid, coords: Coords) -> Option<char> {
    grid.get(coords.y)
        .and_then(|row| row.get(coords.x))
        .copied()
}

type Grid = Vec<Vec<char>>;

fn find_s_and_e(grid: &Grid) -> (Coords, Coords) {
    let mut start = Coords::default();
    let mut end = Coords::default();
    for (y, v) in grid.iter().enumerate() {
        for (x, o) in v.iter().enumerate() {
            if *o == 'S' {
                start.x = x;
                start.y = y;
            } else if *o == 'E' {
                end.x = x;
                end.y = y;
            }
            if start.is_set() && end.is_set() {
                break;
            }
        }
    }
    (start, end)
}

fn djikstra(start: Coords, end: Coords, grid: &Grid) -> (u32, HashMap<State, State>) {
    let mut queue = Vec::new();
    let mut dist = HashMap::new();
    let mut prev = HashMap::new();
    let mut visited = HashSet::new();

    let initial_state = State::new(start);
    queue.push(initial_state);
    dist.insert(initial_state, 0);

    while !queue.is_empty() {
        queue.sort_by_key(|state| u32::MAX - dist.get(state).unwrap_or(&u32::MAX));
        let current = queue.pop().unwrap();

        if visited.contains(&current) {
            continue;
        }
        visited.insert(current);

        if current.is_end(end) {
            return (dist[&current], prev);
        }

        for (next_state, cost) in current.next_states(grid) {
            let new_dist = dist[&current] + cost;
            if new_dist < dist.get(&next_state).copied().unwrap_or(u32::MAX) {
                dist.insert(next_state, new_dist);
                prev.insert(next_state, current);
                queue.push(next_state);
            }
        }
    }

    panic!("No path found to end");
}

fn print_path(start: Coords, end: Coords, grid: &Grid, path: HashMap<State, State>) {
    if !PRINT {
        return;
    }
    let visited_cells = get_visited_cells(start, end, path);
    for (y, v) in grid.iter().enumerate() {
        for (x, o) in v.iter().enumerate() {
            if visited_cells.contains(&Coords { x, y }) {
                print!("•");
            } else {
                match o {
                    '#' => print!("█"),
                    '.' => print!(" "),
                    c => print!("{c}"),
                }
            }
        }
        println!()
    }
}

fn get_visited_cells(start: Coords, end: Coords, path: HashMap<State, State>) -> HashSet<Coords> {
    let mut visited_cells = HashSet::new();

    let possible_end_states = [
        State {
            coords: end,
            dir: (1, 0),
        },
        State {
            coords: end,
            dir: (-1, 0),
        },
        State {
            coords: end,
            dir: (0, 1),
        },
        State {
            coords: end,
            dir: (0, -1),
        },
    ];

    let mut current_state = None;
    for &end_state in &possible_end_states {
        if path.contains_key(&end_state) {
            current_state = Some(path[&end_state]);
            break;
        }
    }

    let mut current_state = current_state.expect("No valid end state found in path");
    while current_state.coords != start {
        visited_cells.insert(current_state.coords);
        current_state = path[&current_state];
    }

    visited_cells
}

fn djikstra_all_paths(start: Coords, end: Coords, grid: &Grid) -> HashMap<State, Vec<State>> {
    let mut queue = Vec::new();
    let mut dist = HashMap::new();
    let mut prev = HashMap::new();
    let mut visited = HashSet::new();

    let initial_state = State::new(start);
    queue.push(initial_state);
    dist.insert(initial_state, 0);
    prev.insert(initial_state, vec![]);

    let mut min_end_dist = u32::MAX;

    while !queue.is_empty() {
        queue.sort_by_key(|state| u32::MAX - dist.get(state).unwrap_or(&u32::MAX));
        let current = queue.pop().unwrap();

        if visited.contains(&current) {
            continue;
        }
        visited.insert(current);

        let current_dist = dist[&current];

        if current.is_end(end) {
            min_end_dist = min_end_dist.min(current_dist);
            continue;
        }

        if current_dist > min_end_dist {
            continue;
        }

        for (next_state, cost) in current.next_states(grid) {
            let new_dist = current_dist + cost;

            match dist.get(&next_state) {
                Some(&existing_dist) if new_dist == existing_dist => {
                    prev.get_mut(&next_state).unwrap().push(current);
                }
                Some(&existing_dist) if new_dist < existing_dist => {
                    dist.insert(next_state, new_dist);
                    prev.insert(next_state, vec![current]);
                    queue.push(next_state);
                }
                Some(_) => (),
                None => {
                    dist.insert(next_state, new_dist);
                    prev.insert(next_state, vec![current]);
                    queue.push(next_state);
                }
            }
        }
    }

    prev
}

fn get_all_visited_cells(
    start: Coords,
    end: Coords,
    paths: HashMap<State, Vec<State>>,
) -> HashSet<Coords> {
    let mut all_visited = HashSet::new();
    let mut to_process = Vec::new();

    // Find all end states
    for (state, _) in paths.iter() {
        if state.coords == end {
            to_process.push(state);
        }
    }

    // Process each path from each end state
    for &end_state in to_process.iter() {
        collect_all_paths(end_state, start, &paths, &mut all_visited);
    }

    all_visited
}

fn collect_all_paths(
    current: &State,
    start: Coords,
    paths: &HashMap<State, Vec<State>>,
    visited: &mut HashSet<Coords>,
) {
    visited.insert(current.coords);

    if current.coords == start {
        return;
    }

    if let Some(prev_states) = paths.get(current) {
        for prev_state in prev_states {
            collect_all_paths(prev_state, start, paths, visited);
        }
    }
}
