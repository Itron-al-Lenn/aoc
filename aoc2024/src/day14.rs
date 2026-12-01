use std::collections::HashMap;
use std::collections::HashSet;

use advent_of_utils::AocOption;
use advent_of_utils::Solution;
use text_io::scan;

const X_BOUNDARY: i32 = 101;
const Y_BOUNDARY: i32 = 103;
const PRINT: bool = false;

pub struct Day14;

impl Solution for Day14 {
    fn part1(&self, input: String) -> AocOption {
        let mut robos: Vec<Robo> = vec![];
        input.lines().for_each(|line| robos.push(Robo::new(line)));
        for _ in 0..100 {
            robos.iter_mut().for_each(|r| r.mov());
        }
        get_sol(robos).into()
    }

    fn part2(&self, input: String) -> AocOption {
        let mut robos: Vec<Robo> = vec![];
        input.lines().for_each(|line| robos.push(Robo::new(line)));
        let mut turn = 0;
        loop {
            turn += 1;
            robos.iter_mut().for_each(|r| r.mov());
            let coords: HashSet<(i32, i32)> = robos.iter().map(|r| r.coords()).collect();
            if coords.len() != robos.len() {
                continue;
            }
            if has_continuous_horizontal_line(15, &coords) {
                if PRINT {
                    print_robos(turn, coords)
                }
                return turn.into();
            }
        }
    }
}
struct Robo {
    x: i32,
    y: i32,
    x_vel: i32,
    y_vel: i32,
}

//p=56,68 v=1,-12
impl Robo {
    pub fn new(line: &str) -> Robo {
        let (x, y, x_vel, y_vel): (i32, i32, i32, i32);
        scan!(line.bytes() => "p={},{} v={},{}\n", x, y, x_vel, y_vel);
        Robo { x, y, x_vel, y_vel }
    }
    pub fn mov(&mut self) {
        self.x += self.x_vel;
        self.y += self.y_vel;
        self.x = self.x.rem_euclid(X_BOUNDARY);
        self.y = self.y.rem_euclid(Y_BOUNDARY);
    }
    pub fn get_q(&self) -> u8 {
        let x = match self.x {
            x if x > X_BOUNDARY / 2 => 1,
            x if x < X_BOUNDARY / 2 => 2,
            _ => 100,
        };
        let y = match self.y {
            y if y > Y_BOUNDARY / 2 => 0,
            y if y < Y_BOUNDARY / 2 => 2,
            _ => 100,
        };
        x + y
    }
    pub fn coords(&self) -> (i32, i32) {
        (self.x, self.y)
    }
}

fn get_sol(robos: Vec<Robo>) -> i32 {
    let (mut q1, mut q2, mut q3, mut q4) = (0, 0, 0, 0);
    for r in robos {
        match r.get_q() {
            1 => q1 += 1,
            2 => q2 += 1,
            3 => q3 += 1,
            4 => q4 += 1,
            _ => (),
        }
    }
    q1 * q2 * q3 * q4
}

fn print_robos(turn: i32, robos: HashSet<(i32, i32)>) {
    println!("Turn {turn}: ");
    for y in 0..Y_BOUNDARY {
        for x in 0..X_BOUNDARY {
            if robos.contains(&(x, y)) {
                print!("█");
            } else {
                print!("░")
            }
        }
        println!();
    }
    println!();
}

fn has_continuous_horizontal_line(length: usize, coords: &HashSet<(i32, i32)>) -> bool {
    // Create a map from y-coordinate to a HashSet of x-coordinates
    let mut points_by_row: HashMap<i32, HashSet<i32>> = HashMap::new();

    // Group x-coordinates by y-coordinate
    for &(x, y) in coords {
        points_by_row.entry(y).or_default().insert(x);
    }

    // Check each row
    for x_coords in points_by_row.values() {
        if has_continuous_sequence_of_20(length, x_coords) {
            return true;
        }
    }

    false
}

fn has_continuous_sequence_of_20(length: usize, x_coords: &HashSet<i32>) -> bool {
    if x_coords.len() < length {
        return false;
    }

    let min_x = *x_coords.iter().min().unwrap();
    let max_x = *x_coords.iter().max().unwrap();

    if max_x - min_x + 1 < 20 {
        return false;
    }

    let mut current_len = 0;
    let mut current_x = min_x;

    while current_x <= max_x {
        if x_coords.contains(&current_x) {
            current_len += 1;
            if current_len >= 20 {
                return true;
            }
        } else {
            current_len = 0;
        }
        current_x += 1;
    }

    false
}
