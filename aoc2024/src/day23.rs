use std::collections::{HashMap, HashSet};

use advent_of_utils::{AocOption, Solution};
use itertools::Itertools;
use petgraph::graph::UnGraph;

pub struct Day23;

impl Solution for Day23 {
    fn part1(&self, input: String) -> AocOption {
        let mut graph = UnGraph::<&str, ()>::new_undirected();
        let mut node_map = HashMap::new();

        input.lines().for_each(|line| {
            if let Some((a, b)) = line.split_once('-') {
                let ai = *node_map.entry(a).or_insert_with(|| graph.add_node(a));
                let bi = *node_map.entry(b).or_insert_with(|| graph.add_node(b));
                graph.add_edge(ai, bi, ());
            }
        });

        find_triangles(&graph)
            .iter()
            .filter(|set| set.iter().any(|computer| computer.starts_with('t')))
            .count()
            .into()
    }

    fn part2(&self, input: String) -> AocOption {
        let mut graph = UnGraph::<&str, ()>::new_undirected();
        let mut node_map = HashMap::new();

        input.lines().for_each(|line| {
            if let Some((a, b)) = line.split_once('-') {
                let ai = *node_map.entry(a).or_insert_with(|| graph.add_node(a));
                let bi = *node_map.entry(b).or_insert_with(|| graph.add_node(b));
                graph.add_edge(ai, bi, ());
            }
        });

        let mut cluster = find_largest_cluster(&graph).into_iter().collect_vec();
        cluster.sort();
        cluster.join(",").into()
    }
}

fn find_triangles<'a>(graph: &'a UnGraph<&'a str, ()>) -> Vec<HashSet<&'a str>> {
    let mut triangles = Vec::new();
    let node_indices: Vec<_> = graph.node_indices().collect();

    for &i in &node_indices {
        for &j in &node_indices {
            if i >= j {
                continue;
            }

            for &k in &node_indices {
                if j >= k {
                    continue;
                }

                if graph.contains_edge(i, j)
                    && graph.contains_edge(j, k)
                    && graph.contains_edge(k, i)
                {
                    triangles.push(HashSet::from([graph[i], graph[j], graph[k]]));
                }
            }
        }
    }

    triangles
}

fn find_largest_cluster<'a>(graph: &'a UnGraph<&'a str, ()>) -> HashSet<&'a str> {
    let node_indices: Vec<_> = graph.node_indices().collect();
    let mut largest_cluster = HashSet::new();

    let is_complete_subgraph = |nodes: &HashSet<_>| {
        nodes.iter().all(|&n1| {
            nodes.iter().all(|&n2| {
                if n1 == n2 {
                    true
                } else {
                    graph.contains_edge(n1, n2)
                }
            })
        })
    };

    for &start in &node_indices {
        let mut current_cluster = HashSet::new();
        current_cluster.insert(start);

        let mut candidates: HashSet<_> = graph.neighbors(start).collect();

        while !candidates.is_empty() {
            let mut next_candidates = HashSet::new();

            for node in candidates {
                let mut new_cluster = current_cluster.clone();
                new_cluster.insert(node);

                if is_complete_subgraph(&new_cluster) {
                    current_cluster.insert(node);
                    next_candidates.extend(
                        graph
                            .neighbors(node)
                            .filter(|&n| !current_cluster.contains(&n)),
                    );
                }
            }

            candidates = next_candidates;
        }

        if current_cluster.len() > largest_cluster.len() {
            largest_cluster = current_cluster
                .iter()
                .map(|&node_idx| graph[node_idx])
                .collect();
        }
    }

    largest_cluster
}
