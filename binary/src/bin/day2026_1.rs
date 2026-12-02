use binary::{output, read};

fn main() {
    let map = count(read().lines().map(|a| a.trim().parse().unwrap()));
    let p1: u64 = sort(map).rev().take(3).product();
    let p2: u64 = sort(map).take(3).product();

    output(p1, p2);
}

#[inline]
fn count(input: impl Iterator<Item = usize>) -> [u64; 1000] {
    let mut map = [0; 1000];
    for i in input {
        map[i] += 1;
    }
    map
}

#[inline]
fn sort(map: [u64; 1000]) -> impl DoubleEndedIterator<Item = u64> {
    let mut pairs: [(u64, u64); 1000] = core::array::from_fn(|v| (map[v], v as u64));
    pairs.sort_unstable();
    pairs.into_iter().filter(|&(c, _)| c > 0).map(|(_, v)| v)
}
