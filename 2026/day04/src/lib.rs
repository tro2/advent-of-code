pub fn part01(input: &str) -> usize {
    let mut instructions = 0usize;

    for barcode in input.lines() {
        instructions += find_min_sequence_len(barcode)
    }

    instructions
}

fn find_min_sequence_len(barcode: &str) -> usize {
    // for each sequence length s, divide barcode indicies into groups that will map to index i < s
    // find pairs of conflicting indicies (chars don't equal each other and not equal ?)
    // for each those pairs, the length between them is not a valid sequence length, as well as all
    // of its divisors

    let bytes = barcode.as_bytes();
    let n = bytes.len();
    let mut candidate_lengths = vec![true; n + 1];

    for length in 1..n {
        if !candidate_lengths[length] {
            continue;
        }

        let mut valid = true;

        for pattern_slot in 0..length {
            let mut first_idx = usize::MAX;

            for i in (pattern_slot..n).step_by(length) {
                // skips adding ? to groups since their purpose is to find conflicts and ? cannot
                // conflict with anything
                if bytes[i] == b'?' {
                    continue;
                }

                if first_idx == usize::MAX {
                    first_idx = i;
                    continue;
                }
                
                let distance = i - first_idx;
                
                if !candidate_lengths[distance] {
                    continue;
                }

                if conflicts(bytes[first_idx], bytes[i]) {
                    valid = false;
                    invalidate_divisors(i - first_idx, &mut candidate_lengths);
                }
            }
        }

        if valid {
            return length;
        }
    }

    barcode.len()
}

fn invalidate_divisors(s: usize, candidates: &mut [bool]) {
    for i in 1..=s.isqrt() {
        if s % i == 0 {
            candidates[i] = false;
            candidates[s / i] = false;
        }
    }
}

fn conflicts(a: u8, b: u8) -> bool {
    a != b && a != b'?' && b != b'?'
}

pub fn part02(input: &str) -> usize {
    let cleaned = input.replace('\n', "");

    find_min_sequence_len(&cleaned)
}

#[cfg(test)]
mod day04_tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../inputs/example.txt");
    const EXAMPLEP2: &str = include_str!("../inputs/examplep2.txt");
    const INPUT: &str = include_str!("../inputs/input.txt");

    #[test]
    fn part01_example() {
        assert_eq!(part01(EXAMPLE), 16)
    }

    #[test]
    fn part01_input() {
        assert_eq!(part01(INPUT), 8124)
    }

    #[test]
    fn part02_example() {
        assert_eq!(part02(EXAMPLEP2), 16)
    }

    #[test]
    fn part02_input() {
        assert_eq!(part02(INPUT), 1574)
    }
}
