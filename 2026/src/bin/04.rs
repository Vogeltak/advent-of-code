use itertools::Itertools;

fn validate_cycle(i: usize, barcode: &str) -> bool {
    let mut bucket_claim = vec![None; i];

    for (j, c) in (0..i).cycle().zip(barcode.chars()) {
        if c == '?' {
            continue;
        }

        match bucket_claim[j] {
            Some(claim) => {
                if claim != c {
                    return false;
                }
            }
            None => bucket_claim[j] = Some(c),
        }
    }

    true
}

fn find_minimum_cycle(barcode: &str) -> usize {
    (1..=barcode.len())
        .find(|i| validate_cycle(*i, barcode))
        .unwrap()
}

#[aoc::main(04)]
fn main(input: &str) -> (usize, usize) {
    let barcodes = input.lines().map(|l| l.trim()).collect_vec();

    let p2 = find_minimum_cycle(barcodes.iter().join("").as_str());

    let p1 = barcodes.into_iter().map(find_minimum_cycle).sum();

    (p1, p2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST: &'static str = "rgbrgbrgbr
                                ?rv
                                o??v???y
                                ??bg?v??
                                ??b?????
                                ???";

    #[test]
    fn sample_input() {
        let barcodes = TEST.lines().map(|l| l.trim()).collect_vec();

        let mut p1 = 0;
        for b in barcodes {
            let c = find_minimum_cycle(b);
            println!("[cycle {c}] {b}");
            p1 += c;
        }

        assert_eq!(p1, 16);
    }
}
