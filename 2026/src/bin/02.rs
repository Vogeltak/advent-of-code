use itertools::Itertools;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn value(&self) -> usize {
        *self as usize
    }

    fn distance_to(&self, next: Waypoint) -> usize {
        if next > *self {
            next.value() - self.value()
        } else {
            (6 - self.value()) + next.value()
        }
    }
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => unreachable!(),
        }
    }
}

fn distance_for_program<I: Iterator<Item = Waypoint>>(program: I) -> usize {
    program.tuple_windows().map(|(a, b)| a.distance_to(b)).sum()
}

#[aoc::main(02)]
fn main(input: &str) -> (usize, usize) {
    let program = input.chars().map(Waypoint::from).collect_vec();

    let p1 = distance_for_program(
        [Waypoint::Red]
            .into_iter()
            .chain(program.clone().into_iter()),
    );

    let (sorted_program, all_red_instructions): (Vec<_>, Vec<_>) = [Waypoint::Red]
        .into_iter()
        .chain(program.into_iter())
        .sorted_unstable()
        .rev()
        .partition(|i| *i != Waypoint::Red);

    let p2 = distance_for_program(
        all_red_instructions
            .into_iter()
            .chain(sorted_program.into_iter()),
    );

    (p1, p2)
}
