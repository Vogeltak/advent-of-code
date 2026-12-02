use std::collections::HashMap;

use itertools::Itertools;

#[aoc::main(01)]
fn main(input: &str) -> (usize, usize) {
    let ids: Vec<usize> = input.lines().filter_map(|l| l.parse().ok()).collect();

    let mut histogram = HashMap::new();
    for id in ids.into_iter() {
        histogram.entry(id).and_modify(|e| *e += 1).or_insert(1);
    }

    let sorted_histogram: Vec<(usize, usize)> = histogram
        .into_iter()
        .sorted_unstable_by(|a, b| Ord::cmp(&a.1, &b.1))
        .collect();

    let p1 = sorted_histogram
        .iter()
        .rev()
        .take(3)
        .map(|(id, _)| *id)
        .product();

    let p2 = sorted_histogram.iter().take(3).map(|(id, _)| *id).product();

    (p1, p2)
}
