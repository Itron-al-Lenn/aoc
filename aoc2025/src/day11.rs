use std::collections::HashMap;

use advent_of_utils::{AocOption, Solution};

pub struct Day11;

impl Solution for Day11 {
    fn part1(&self, input: String) -> AocOption {
        let map: HashMap<&str, Vec<&str>> = input
            .lines()
            .map(|s| s.split_once(": ").expect("Malformed input"))
            .map(|(key, values)| (key, values.split_ascii_whitespace().collect()))
            .collect();

        dfs(&map, &mut HashMap::new(), "you", "out").into()
    }

    fn part2(&self, input: String) -> AocOption {
        let map: HashMap<&str, Vec<&str>> = input
            .lines()
            .map(|s| s.split_once(": ").expect("Malformed input"))
            .map(|(key, values)| (key, values.split_ascii_whitespace().collect()))
            .collect();

        (dfs(&map, &mut HashMap::new(), "svr", "fft")
            * dfs(&map, &mut HashMap::new(), "fft", "dac")
            * dfs(&map, &mut HashMap::new(), "dac", "out")
            + dfs(&map, &mut HashMap::new(), "svr", "dac")
                * dfs(&map, &mut HashMap::new(), "dac", "fft")
                * dfs(&map, &mut HashMap::new(), "fft", "out"))
        .into()
    }
}

fn dfs<'a>(
    map: &HashMap<&'a str, Vec<&'a str>>,
    cache: &mut HashMap<&'a str, usize>,
    from: &'a str,
    to: &str,
) -> usize {
    if let Some(neighbours) = map.get(from) {
        if neighbours.contains(&to) {
            return 1;
        }

        if let Some(&cache_hit) = cache.get(&from) {
            return cache_hit;
        }

        let count = neighbours
            .iter()
            .map(|neighbour| dfs(map, cache, neighbour, to))
            .sum();
        cache.insert(from, count);
        count
    } else {
        0
    }
}
