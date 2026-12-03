use std::collections::HashSet;

use itertools::Itertools;

#[aoc::main(03)]
fn main(input: &str) -> (usize, usize) {
    let forest = input.lines().map(|l| l.chars().collect_vec()).collect_vec();

    // Strategy:
    // - only look for top-left squares
    // - store as ((top left coords), (bottom right coords)) in a hash set

    let height = forest.len();
    let width = forest[0].len();

    let mut squares: HashSet<((usize, usize), (usize, usize))> = HashSet::new();

    // Visiting every cell at least once to determine how many squares exist
    // with that cell as the top left corner.
    for y in 0..height {
        for x in 0..width {
            // Skip if cell itself is not a tree
            if forest[y][x] != '#' {
                continue;
            }

            // Walk all other cells to the right to find other trees
            for x2 in x + 1..width {
                // Skip if this is not a tree
                if forest[y][x2] != '#' {
                    continue;
                }

                // Found a top right corner candidate
                let size = x2 - x;
                let y2 = y + size;

                // Can't make a square outside the forest
                if y2 >= height {
                    continue;
                }

                // Check if we can make a square of this size
                if forest[y2][x] == '#' && forest[y2][x2] == '#' {
                    // Found a square! Adding to our set.
                    squares.insert(((y, x), (y2, x2)));
                }
            }
        }
    }

    let p1 = squares.len();

    // Rotated squares come in addition to the regular squares from part 1.
    for y in 0..height {
        for x in 0..width {
            // Skip if cell itself is not a tree
            if forest[y][x] != '#' {
                continue;
            }

            // A rotated square has its "top right" corner somewhere at x2 > x and y2 > y
            // so that's the area we have to search for each candidate.
            for x2 in x + 1..width {
                for y2 in y + 1..height {
                    // Skip if this is not a tree
                    if forest[y2][x2] != '#' {
                        continue;
                    }

                    let x_size = x2 - x;
                    let y_size = y2 - y;

                    // "bottom right"
                    let Some(x3) = x2.checked_sub(y_size) else {
                        continue;
                    };
                    let Some(y3) = y2.checked_add(x_size) else {
                        continue;
                    };
                    // "bottom left"
                    let Some(x4) = x.checked_sub(y_size) else {
                        continue;
                    };
                    let Some(y4) = y.checked_add(x_size) else {
                        continue;
                    };

                    if forest
                        .get(y3)
                        .and_then(|row| row.get(x3))
                        .is_some_and(|c| *c == '#')
                        && forest
                            .get(y4)
                            .and_then(|row| row.get(x4))
                            .is_some_and(|c| *c == '#')
                    {
                        // Found a rotated square!
                        squares.insert(((y, x), (y3, x3)));
                    }
                }
            }
        }
    }

    let p2 = squares.len();

    (p1, p2)
}
