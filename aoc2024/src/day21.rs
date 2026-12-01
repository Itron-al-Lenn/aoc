use advent_of_utils::Solution;
use std::collections::{HashMap, VecDeque};

pub struct Day21;

impl Solution for Day21 {
    fn part1(&self, input: String) -> advent_of_utils::AocOption {
        let values: Vec<String> = input.lines().map(|line| line.trim().to_string()).collect();
        let mut ret = 0;
        let mut robot_cache = HashMap::new();

        for row in values {
            let mut result = 0;
            let (mut x, mut y) = Keypad::get_coords('A');

            for val in row.chars() {
                let (dx, dy) = Keypad::get_coords(val);
                let cost = cheapest(x, y, dx, dy, 3, &mut robot_cache);
                result += cost;
                x = dx;
                y = dy;
            }

            let value: i64 = row[..row.len() - 1]
                .trim_start_matches('0')
                .parse()
                .unwrap_or(0);

            ret += result * value;
        }
        ret.into()
    }

    fn part2(&self, input: String) -> advent_of_utils::AocOption {
        let values: Vec<String> = input.lines().map(|line| line.trim().to_string()).collect();
        let mut ret = 0;
        let mut robot_cache = HashMap::new();

        for row in values {
            let mut result = 0;
            let (mut x, mut y) = Keypad::get_coords('A');

            for val in row.chars() {
                let (dx, dy) = Keypad::get_coords(val);
                let cost = cheapest(x, y, dx, dy, 26, &mut robot_cache);
                result += cost;
                x = dx;
                y = dy;
            }

            let value: i64 = row[..row.len() - 1]
                .trim_start_matches('0')
                .parse()
                .unwrap_or(0);

            ret += result * value;
        }
        ret.into()
    }
}

type Cache = HashMap<(i32, i32, i32, i32, i32, (i32, i32)), i64>;
type RobotCache = HashMap<(String, i32), i64>;

struct Keypad;

impl Keypad {
    fn get_coords(c: char) -> (i32, i32) {
        match c {
            '0' => (1, 0),
            'A' => (2, 0),
            '1' => (0, 1),
            '2' => (1, 1),
            '3' => (2, 1),
            '4' => (0, 2),
            '5' => (1, 2),
            '6' => (2, 2),
            '7' => (0, 3),
            '8' => (1, 3),
            '9' => (2, 3),
            _ => panic!("{c} is not a vallid number key"),
        }
    }
}

struct Arrowpad;

impl Arrowpad {
    fn get_coords(c: char) -> (i32, i32) {
        match c {
            '<' => (0, 0),
            'v' => (1, 0),
            '>' => (2, 0),
            '^' => (1, 1),
            'A' => (2, 1),
            _ => panic!("{c} is not a vallid arrow key"),
        }
    }
}
#[derive(Clone, Debug)]
struct Position {
    x: i32,
    y: i32,
    path: String,
}

fn best_dirpad(
    x: i32,
    y: i32,
    dx: i32,
    dy: i32,
    robots: i32,
    dir_cache: &mut Cache,
    robot_cache: &mut RobotCache,
) -> i64 {
    if let Some(&result) = dir_cache.get(&(x, y, dx, dy, robots, (0, 1))) {
        return result;
    }

    let mut ret = i64::MAX;
    let mut todo = VecDeque::new();
    todo.push_back(Position {
        x,
        y,
        path: String::new(),
    });

    while !todo.is_empty() {
        let pos = todo.pop_front().unwrap();
        if (pos.x, pos.y) == (dx, dy) {
            let mut new_path = pos.path.clone();
            new_path.push('A');
            let robot_result = best_robot(&new_path, robots - 1, robot_cache);
            ret = ret.min(robot_result);
        } else if (pos.x, pos.y) != (0, 1) {
            let directions = vec![(-1, 0, "<"), (1, 0, ">"), (0, -1, "^"), (0, 1, "v")];

            for (ox, oy, val) in directions {
                if is_dir(pos.x, dx, ox) || is_dir(pos.y, dy, oy) {
                    let mut new_path = pos.path.clone();
                    new_path.push_str(val);
                    todo.push_back(Position {
                        x: pos.x + ox,
                        y: pos.y + oy,
                        path: new_path,
                    });
                }
            }
        }
    }

    dir_cache.insert((x, y, dx, dy, robots, (0, 1)), ret);
    ret
}

fn best_robot(path: &str, robots: i32, cache: &mut RobotCache) -> i64 {
    if let Some(&result) = cache.get(&(path.to_string(), robots)) {
        return result;
    }

    if robots == 1 {
        return path.len() as i64;
    }

    let (mut x, mut y) = Arrowpad::get_coords('A');
    let mut ret = 0;

    let mut dir_cache = HashMap::new();

    for val in path.chars() {
        let (dx, dy) = Arrowpad::get_coords(val);
        let cost = best_dirpad(x, y, dx, dy, robots, &mut dir_cache, cache);
        ret += cost;
        x = dx;
        y = dy;
    }

    cache.insert((path.to_string(), robots), ret);
    ret
}

fn is_dir(start: i32, dest: i32, change: i32) -> bool {
    (change < 0 && dest < start) || (change > 0 && dest > start)
}

fn cheapest(x: i32, y: i32, dx: i32, dy: i32, robots: i32, robot_cache: &mut RobotCache) -> i64 {
    let mut ret = i64::MAX;
    let mut todo = VecDeque::new();
    todo.push_back(Position {
        x,
        y,
        path: String::new(),
    });

    while !todo.is_empty() {
        let pos = todo.pop_front().unwrap();
        if (pos.x, pos.y) == (dx, dy) {
            let mut new_path = pos.path.clone();
            new_path.push('A');
            let result = best_robot(&new_path, robots, robot_cache);
            ret = ret.min(result);
        } else if (pos.x, pos.y) != (0, 0) {
            let directions = vec![(-1, 0, "<"), (1, 0, ">"), (0, -1, "^"), (0, 1, "v")];

            for (ox, oy, val) in directions {
                if is_dir(pos.x, dx, ox) || is_dir(pos.y, dy, oy) {
                    let mut new_path = pos.path.clone();
                    new_path.push_str(val);
                    todo.push_back(Position {
                        x: pos.x + ox,
                        y: pos.y + oy,
                        path: new_path,
                    });
                }
            }
        }
    }
    ret
}
