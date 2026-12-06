use std::collections::HashMap;

use itertools::Itertools;

#[derive(Debug)]
struct Corner {
    id: usize,
    a: Vec<usize>,
    b: Vec<usize>,
}

impl Corner {
    fn new(id: usize, start: [usize; 2], sides: &HashMap<&usize, &Vec<usize>>) -> Self {
        let a = build_side(id, start[0], sides);
        assert_eq!(a.len(), 39);
        let b = build_side(id, start[1], sides);
        assert_eq!(b.len(), 39);

        Self { id, a, b }
    }
}

fn build_side(corner: usize, start: usize, sides: &HashMap<&usize, &Vec<usize>>) -> Vec<usize> {
    let mut side = vec![start];
    // Find the first extra side light manually because the corner ID is special.
    let next = sides
        .get(&start)
        .unwrap()
        .iter()
        .find(|s| **s != corner && sides.contains_key(s))
        .unwrap();
    side.push(*next);

    while let Some(next) = sides
        .get(&side.last().unwrap())
        .unwrap()
        .iter()
        .find(|s| **s != side[side.len() - 2] && sides.contains_key(s))
    {
        side.push(*next);
    }

    side
}

fn find_next_inward(
    cur: usize,
    outer_neighbor: Option<usize>,
    neighbors: [usize; 2],
    grid: &HashMap<usize, Vec<usize>>,
) -> (usize, [usize; 2]) {
    // The next middle light is the one that is a neighbor of the current one
    // but is not our outer- or side neighbor.
    let next = *grid
        .get(&cur)
        .unwrap()
        .iter()
        .find(|l| outer_neighbor.is_none_or(|o| o != **l) && !neighbors.contains(*l))
        .unwrap();

    // Then our new side neighbors are neighbors of next AND our previous side neighbors
    // and not our current light.
    let new_neighbors = grid
        .get(&next)
        .unwrap()
        .iter()
        .cloned()
        .filter(|l| *l != cur && grid.get(l).unwrap().iter().any(|c| neighbors.contains(c)))
        .collect_vec()
        .try_into()
        .unwrap();

    (next, new_neighbors)
}

#[aoc::main(06)]
fn main(input: &str) -> (usize, usize) {
    let mut grid: HashMap<usize, Vec<usize>> = HashMap::new();

    input
        .lines()
        .filter_map(|l| l.split_once('-'))
        .for_each(|(id, conns)| {
            let id = id.parse().unwrap();
            let conns: Vec<usize> = conns.split(",").map(|c| c.parse().unwrap()).collect_vec();

            // First insert the new light and all its connections
            let entry = grid.entry(id).or_default();
            for c in conns.iter() {
                entry.push(*c);
            }

            // Then also do a backward pass (since they're bidirectional)
            for c in conns {
                grid.entry(c).or_default().push(id);
            }
        });

    println!("Number of lights in the grid: {}", grid.len());

    // All corners only have two connections
    let corners = grid
        .iter()
        .filter(|(_, conns)| conns.len() == 2)
        .collect_vec();

    assert_eq!(corners.len(), 4);

    // All sides only have three connections
    let sides: HashMap<_, _> = grid.iter().filter(|(_, conns)| conns.len() == 3).collect();

    assert_eq!(sides.len(), 4 * 39);

    let c1 = Corner::new(
        *corners[0].0,
        corners[0].1.clone().try_into().unwrap(),
        &sides,
    );

    println!("{c1:?}");

    // Diving into the heart of the grid until the twenty-first row (middle)

    let mut cur = c1.a[19];
    let mut prev = None;
    let mut neighbors = [c1.a[18], c1.a[20]];

    let mut middle = vec![cur];

    for _ in 0..40 {
        let (next, new_neighbors) = find_next_inward(cur, prev, neighbors, &grid);
        prev = Some(cur);
        middle.push(next);
        cur = next;
        neighbors = new_neighbors;
    }

    println!("complete middle row ({}): {middle:?}", middle.len());

    // Middle of the grid is the middle cell from the middle row
    let p1 = middle[20];

    (p1, 0)
}
