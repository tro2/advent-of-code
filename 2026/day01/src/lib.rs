use std::collections::HashMap;

pub fn part01(input: &str) -> usize {
    let nums = usize_vec_from_str(input);

    let mut counts = HashMap::new();

    for num in nums {
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut counts = counts.into_iter().collect::<Vec<_>>();

    counts.sort_unstable_by(|a, b| b.1.cmp(&a.1));

    counts
        .into_iter()
        .take(3)
        .fold(1, |acc, (key, _count)| acc * key)
}

pub fn part02(input: &str) -> usize {
    let nums = usize_vec_from_str(input);

    let mut counts = HashMap::new();

    for num in nums {
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut counts = counts.into_iter().collect::<Vec<_>>();

    counts.sort_unstable_by(|a, b| a.1.cmp(&b.1));

    counts
        .into_iter()
        .take(3)
        .fold(1, |acc, (key, _count)| acc * key)
}

/// Takes the given newline-separated str and parses a usize list from it
fn usize_vec_from_str(input: &str) -> Vec<usize> {
    input
        .split('\n')
        .filter_map(|x| x.parse::<usize>().ok())
        .collect::<Vec<usize>>()
}

#[cfg(test)]
mod day01_tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../inputs/example.txt");
    const INPUT: &str = include_str!("../inputs/input.txt");

    #[test]
    fn part01_example() {
        assert_eq!(part01(EXAMPLE), 186276)
    }

    #[test]
    fn part01_input() {
        assert_eq!(part01(INPUT), 182499840)
    }

    #[test]
    fn part02_example() {
        assert_eq!(part02(EXAMPLE), 193050)
    }

    #[test]
    fn part02_input() {
        assert_eq!(part02(INPUT), 138043584)
    }
}
