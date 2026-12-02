// roygbv repeating
use std::collections::HashMap;

pub fn part01(input: &str) -> usize {
    let mut dist = 0usize;

    for char in input.chars() {
        let curr = dist % 6;
        let target = match char {
            'r' => 0usize,
            'o' => 1usize,
            'y' => 2usize,
            'g' => 3usize,
            'b' => 4usize,
            'v' => 5usize,
            _ => panic!("invalid character"),
        };

        if curr < target {
            dist += target - curr;
        } else if curr == target {
            dist += 6;
        } else {
            dist += target + 6 - curr;
        }
    }

    dist
}

pub fn part02(input: &str) -> usize {
    let mut counts = HashMap::from([('r', 0), ('o', 0), ('y', 0), ('g', 0), ('b', 0), ('v', 0)]);

    for char in input.chars() {
        *counts.entry(char).or_insert(0usize) += 1;
    }

    let optimal = [
        "r".repeat(counts[&'r']),
        "v".repeat(counts[&'v']),
        "b".repeat(counts[&'b']),
        "g".repeat(counts[&'g']),
        "y".repeat(counts[&'y']),
        "o".repeat(counts[&'o']),
    ].join("");

    part01(&optimal)
}

#[cfg(test)]
mod day02_tests {
    use super::*;

    const EXAMPLE1: &str = "obbvb";
    const EXAMPLE2: &str = "roygbv";
    const EXAMPLE3: &str = "vbgyor";
    const EXAMPLE4: &str = "vvvvvv";
    const EXAMPLE5: &str = "rybryb";
    const EXAMPLE6: &str = "vrvbvg";
    const EXAMPLE7: &str = "groovyyoyo";
    const EXAMPLE8: &str = "roygbvroygbvroygbv";
    const INPUT: &str = include_str!("../inputs/input.txt");

    #[test]
    fn part01_example1() {
        assert_eq!(part01(EXAMPLE1), 16)
    }

    #[test]
    fn part01_example2() {
        assert_eq!(part01(EXAMPLE2), 11)
    }

    #[test]
    fn part01_example3() {
        assert_eq!(part01(EXAMPLE3), 30)
    }

    #[test]
    fn part01_example4() {
        assert_eq!(part01(EXAMPLE4), 35)
    }

    #[test]
    fn part01_input() {
        assert_eq!(part01(INPUT), 3228)
    }

    #[test]
    fn part02_example5() {
        assert_eq!(part02(EXAMPLE5), 32)
    }

    #[test]
    fn part02_example6() {
        assert_eq!(part02(EXAMPLE6), 33)
    }

    #[test]
    fn part02_example7() {
        assert_eq!(part02(EXAMPLE7), 55)
    }

    #[test]
    fn part02_example8() {
        assert_eq!(part02(EXAMPLE8), 103)
    }

    #[test]
    fn part02_input() {
        assert_eq!(part02(INPUT), 5443)
    }
}
