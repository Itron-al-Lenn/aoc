use std::collections::HashSet;

use advent_of_utils::{AocOption, Solution};
use lib::{geo::Vector, parser::by_line};

#[derive(Clone)]
pub struct Day09;

impl Solution for Day09 {
    fn part1(&self, input: String) -> AocOption {
        let parsed_input = by_line(input);
        let mut visited_cells: HashSet<Vector> = [Vector::new(0, 0)].into();
        let mut rope = Rope::default();
        for ins in parsed_input {
            rope.pull(&ins, &mut visited_cells);
        }
        AocOption::Int(visited_cells.len().try_into().expect("Toooo big"))
    }

    fn part2(&self, input: String) -> AocOption {
        let parsed_input = by_line(input);
        let mut visited_cells: HashSet<Vector> = [Vector::new(0, 0)].into();
        let mut rope = LongRope::default();
        for ins in parsed_input {
            rope.pull(&ins, &mut visited_cells);
        }
        AocOption::Int(visited_cells.len().try_into().expect("Toooo big"))
    }
}

fn get_step(s: &str) -> Vector {
    let (direction, magnitude) = s.split_once(' ').expect("Invalid input");
    (match direction {
        "L" => Vector::new(-1, 0),
        "R" => Vector::new(1, 0),
        "U" => Vector::new(0, 1),
        "D" => Vector::new(0, -1),
        _ => panic!("Inavlid input: {s}"),
    }) * magnitude.parse::<i64>().expect("Not a number")
}
fn direction(v: Vector) -> Vector {
    Vector::new(v.x.signum(), v.y.signum())
}

#[derive(Debug, Default)]
struct Rope {
    head: Vector,
    tail: Vector,
}

impl Rope {
    pub fn pull(&mut self, instruction: &str, set: &mut HashSet<Vector>) {
        self.head = self.head + get_step(instruction);
        self.resolve_tail(set);
    }

    fn add_tail(&self, set: &mut HashSet<Vector>) {
        set.insert(self.tail);
    }

    fn resolve_tail(&mut self, set: &mut HashSet<Vector>) {
        let mut diff = self.head - self.tail;
        while diff.x.abs() > 1 || diff.y.abs() > 1 {
            let dir = direction(diff);
            self.tail = self.tail + dir;
            self.add_tail(set);
            diff = self.head - self.tail;
        }
    }
}

#[derive(Debug, Default)]
struct LongRope([Vector; 10]);

impl LongRope {
    fn get_segment(&self, i: usize) -> Rope {
        Rope {
            head: self.0[i],
            tail: self.0[i + 1],
        }
    }

    fn set_segment(&mut self, i: usize, segment: Rope) {
        self.0[i] = segment.head;
        self.0[i + 1] = segment.tail;
    }

    pub fn pull(&mut self, instruction: &str, set: &mut HashSet<Vector>) {
        let step = get_step(instruction);
        let unit = direction(step);
        let n = step.x.abs().max(step.y.abs());
        for _ in 0..n {
            self.0[0] = self.0[0] + unit;
            for i in 0..9 {
                let mut segment = self.get_segment(i);
                segment.resolve_tail(&mut HashSet::new()); // moves at most one cell per step now
                self.set_segment(i, segment);
            }
            set.insert(self.0[9]);
        }
    }
}
