use advent_of_utils::{AocOption, Solution};
use itertools::Itertools;
use union_find::{QuickUnionUf, UnionByRank, UnionBySize, UnionFind};

pub struct Day08;

type Pos3D = (usize, usize, usize);

impl Solution for Day08 {
    fn part1(&self, input: String) -> AocOption {
        let points: Vec<Pos3D> = input
            .lines()
            .map(|line| {
                let mut nums = line.split(',').map(|s| s.parse::<usize>().unwrap());
                (
                    nums.next().unwrap(),
                    nums.next().unwrap(),
                    nums.next().unwrap(),
                )
            })
            .collect();

        let closest_pairs = points
            .iter()
            .copied()
            .enumerate()
            .tuple_combinations()
            .sorted_by_key(|&((_, p1), (_, p2))| get_dist_squared(&p1, &p2))
            .map(|((i1, _), (i2, _))| (i1, i2));

        let mut set = QuickUnionUf::<UnionByRank>::new(points.len());

        for (i, j) in closest_pairs.take(1000) {
            set.union(i, j);
        }

        let mut component_size = vec![0; points.len()];
        for b in 0..points.len() {
            component_size[set.find(b)] += 1;
        }
        component_size
            .into_iter()
            .filter(|s| *s > 1)
            .sorted_by(|a, b| Ord::cmp(b, a))
            .take(3)
            .product::<usize>()
            .into()
    }

    fn part2(&self, input: String) -> AocOption {
        let points: Vec<Pos3D> = input
            .lines()
            .map(|line| {
                let mut nums = line.split(',').map(|s| s.parse::<usize>().unwrap());
                (
                    nums.next().unwrap(),
                    nums.next().unwrap(),
                    nums.next().unwrap(),
                )
            })
            .collect();

        let closest_pairs = points
            .iter()
            .copied()
            .enumerate()
            .tuple_combinations()
            .sorted_by_key(|&((_, p1), (_, p2))| get_dist_squared(&p1, &p2))
            .map(|((i1, _), (i2, _))| (i1, i2));

        let mut set = QuickUnionUf::<UnionBySize>::new(points.len());
        let mut set_size = points.len();
        for (i, j) in closest_pairs {
            if set.find(i) != set.find(j) {
                set.union(i, j);
                set_size -= 1;
                if set_size == 1 {
                    return (points[i].0 * points[j].0).into();
                }
            }
        }
        AocOption::None
    }
}

fn get_dist_squared(pos1: &Pos3D, pos2: &Pos3D) -> usize {
    pos1.0.abs_diff(pos2.0).pow(2) + pos1.1.abs_diff(pos2.1).pow(2) + pos1.2.abs_diff(pos2.2).pow(2)
}
