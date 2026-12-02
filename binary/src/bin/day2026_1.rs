use itertools::Itertools;
use std::collections::HashMap;

use binary::{output, read};

fn main() {
    let map = count(read().lines().map(|a| a.trim().parse().unwrap()));
    let res = sort(map);

    let p1: i64 = res.iter().rev().take(3).product();
    let p2: i64 = res.iter().take(3).product();

    output(p1, p2);
}

#[inline]
fn count(input: impl Iterator<Item = i64>) -> HashMap<i64, i64> {
    let mut map = HashMap::new();
    for i in input {
        *map.entry(i).or_default() += 1;
    }
    map
}

#[inline]
fn sort(map: HashMap<i64, i64>) -> Vec<i64> {
    map.into_iter()
        .sorted_unstable_by_key(|a| a.1)
        .map(|a| a.0)
        .collect()
}
