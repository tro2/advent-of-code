pub fn part01(input: &str) -> usize {
    let _ = input;
    0
}

pub fn part02(input: &str) -> usize {
    let _ = input;
    0
}

#[cfg(test)]
mod day09_tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../inputs/example.txt");
    const PRINT_EXAMPLE: &str = include_str!("../inputs/print_example.txt");
    const EXAMPLE2: &str = include_str!("../inputs/example2.txt");
    const INPUT: &str = include_str!("../inputs/input.txt");

    #[test]
    fn part01_example() {
        assert_eq!(part01(EXAMPLE), 290521)
    }

    #[test]
    fn part01_example2() {
        assert_eq!(part01(EXAMPLE2), 1853455)
    }

    #[test]
    fn part01_input() {
        assert_eq!(part01(INPUT), 8049128194)
    }

    #[test]
    fn part02_example() {
        assert_eq!(part02(EXAMPLE), 0)
    }

    #[test]
    fn part02_input() {
        assert_eq!(part02(INPUT), 0)
    }
}
