use std::collections::{HashSet, VecDeque};

use itertools::Itertools;

#[derive(Copy, Clone, Debug)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace((usize, usize)),
    Octal,
    Remove,
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        match &value[1..value.len() - 1] {
            "oct" => Self::Octal,
            "bksp" => Self::Remove,
            v if v.starts_with("*") => Self::Multiply(v[1..].parse().unwrap()),
            v if v.starts_with("/") => Self::Divide(v[1..].parse().unwrap()),
            v if v.contains("->") => {
                let (from, to) = v.split_once("->").unwrap();
                Self::Replace((from.parse().unwrap(), to.parse().unwrap()))
            }
            v => Self::Append(v.parse().unwrap()),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Microwave {
    presses: usize,
    display: usize,
}

impl Microwave {
    fn run(&mut self, program: Vec<&Button>) -> usize {
        for b in program {
            self.press(*b);
        }

        self.display
    }

    fn press(&mut self, button: Button) {
        self.presses += 1;

        use Button::*;
        match button {
            Append(n) => {
                if self.display == 0 {
                    self.display = n;
                } else {
                    self.display = self.display * 10 + n;
                }
            }
            Multiply(n) => self.display *= n,
            Divide(n) => self.display /= n,
            Replace((from, to)) => {
                self.display = self
                    .display
                    .to_string()
                    .replace(from.to_string().as_str(), to.to_string().as_str())
                    .parse()
                    .unwrap()
            }
            Octal => self.display = format!("{:o}", self.display).parse().unwrap(),
            Remove => self.display /= 10,
        }
    }
}

#[aoc::main(05)]
fn main(input: &str) -> (usize, usize) {
    let buttons = input.split(' ').map(Button::from).collect_vec();

    println!("{buttons:?}");

    let mut seen = HashSet::new();
    let mut m_states = VecDeque::new();
    m_states.push_back(Microwave::default());

    while let Some(m) = m_states.pop_front() {
        if m.presses == 3 {
            continue;
        }

        for b in buttons.iter() {
            let mut m_next = m.clone();
            m_next.press(*b);
            seen.insert(m_next.display);
            m_states.push_back(m_next);
        }
    }

    let p1 = seen.iter().sum();

    // Part 2

    let mut seen = HashSet::new();
    let mut m_states = VecDeque::new();
    m_states.push_back(Microwave::default());

    while let Some(m) = m_states.pop_front() {
        for b in buttons.iter() {
            let mut m_next = m.clone();
            m_next.press(*b);
            if m_next.display > 9_999 {
                // Display doesn't support more than four digits
                continue;
            }
            if seen.insert(m_next.display) {
                m_states.push_back(m_next);
            }
        }
    }

    let p2 = seen.iter().sum();

    (p1, p2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_works() {
        let mut m = Microwave::default();
        let b = Button::Append(9);

        assert_eq!(m.display, 0);
        m.press(b);
        assert_eq!(m.display, 9);
        m.press(b);
        assert_eq!(m.display, 99);
    }

    #[test]
    fn replace_works() {
        let mut m = Microwave { display: 101 };
        let b = Button::Replace((1, 9));
        let b2 = Button::Replace((0, 9));

        m.press(b);
        assert_eq!(m.display, 909);
        m.press(b2);
        assert_eq!(m.display, 999);
    }

    #[test]
    fn remove_works() {
        let mut m = Microwave { display: 98 };
        let b = Button::Remove;

        m.press(b);
        assert_eq!(m.display, 9);
        m.press(b);
        assert_eq!(m.display, 0);
    }
}
