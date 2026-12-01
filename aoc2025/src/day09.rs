use advent_of_utils::{AocOption, Solution};
use itertools::Itertools;
use lib::visualization;

pub struct Day09;

type P2D = (i64, i64);

impl Solution for Day09 {
    fn part1(&self, input: String) -> AocOption {
        input
            .lines()
            .map(parse_points)
            .tuple_combinations()
            .map(get_area)
            .sorted_by(|a, b| Ord::cmp(b, a))
            .next()
            .into()
    }

    fn part2(&self, input: String) -> AocOption {
        let points: Vec<P2D> = input.lines().map(parse_points).collect();

        let width = 960;
        let height = 960;
        visualization::draw_polygon(
            &visualization::scale_points(&points, width, height, 50),
            width,
            height,
            "day09.png",
        );

        points
            .iter()
            .tuple_combinations()
            .filter_map(|(p1, p2)| {
                if is_rect_inside((*p1, *p2), &points) {
                    Some(get_area((*p1, *p2)))
                } else {
                    None
                }
            })
            .sorted_by(|a, b| Ord::cmp(b, a))
            .next()
            .into()
    }
}

fn parse_points(line: &str) -> P2D {
    let mut nums = line.split(',').map(|s| s.parse::<i64>().unwrap());
    (nums.next().unwrap(), nums.next().unwrap())
}

fn get_area(ps: (P2D, P2D)) -> i64 {
    ((i64::abs_diff(ps.0.0, ps.1.0) + 1) * (i64::abs_diff(ps.0.1, ps.1.1) + 1)) as i64
}

fn is_point_on_line(p: P2D, c1: P2D, c2: P2D) -> bool {
    let cross = (c2.0 - c1.0) * (p.1 - c1.1) - (c2.1 - c1.1) * (p.0 - c1.0);
    if cross != 0 {
        return false;
    }
    (p.0 >= c1.0.min(c2.0) && p.0 <= c1.0.max(c2.0))
        && (p.1 >= c1.1.min(c2.1) && p.1 <= c1.1.max(c2.1))
}

fn is_point_inside(p: P2D, points: &[P2D]) -> bool {
    let mut inside = false;
    for (&c1, &c2) in points.iter().circular_tuple_windows() {
        if is_point_on_line(p, c1, c2) {
            return true;
        }
        if (c1.1 > p.1) == (c2.1 > p.1) || c1.1 == c2.1 {
            continue;
        }
        if p.0 < (c2.0 - c1.0) * (p.1 - c1.1) / (c2.1 - c1.1) + c1.0 {
            inside = !inside;
        }
    }
    inside
}

fn get_orient(a: P2D, b: P2D, c: P2D) -> i64 {
    let v = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    v.signum()
}

fn do_lines_intersect(a1: P2D, a2: P2D, b1: P2D, b2: P2D) -> bool {
    get_orient(a1, a2, b1) * get_orient(a1, a2, b2) < 0
        && get_orient(b1, b2, a1) * get_orient(b1, b2, a2) < 0
}

fn is_rect_inside(cs: (P2D, P2D), points: &[P2D]) -> bool {
    let c1 = cs.0;
    let c4 = cs.1;
    let c2 = (c4.0, c1.1);
    let c3 = (c1.0, c4.1);
    let corners = [c1, c2, c3, c4];
    if !corners.iter().all(|&p| is_point_inside(p, points)) {
        return false;
    }

    let rect_edges = [(c1, c2), (c2, c3), (c3, c4), (c4, c1)];
    points.iter().circular_tuple_windows().all(|(&p1, &p2)| {
        rect_edges
            .iter()
            .all(|&(start, end)| !do_lines_intersect(start, end, p1, p2))
    })
}
