pub fn part01(input: &str) -> usize {
    let _ = input;
    0
}

pub fn part02(input: &str) -> usize {
    let _ = input;
    0
}

#[cfg(test)]
mod {{DAY}}_tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../inputs/example.txt");
    const INPUT: &str = include_str!("../inputs/input.txt");

    #[test]
    fn part01_example() {
        assert_eq!(part01(EXAMPLE), 0)
    }

    #[test]
    fn part01_input() {
        assert_eq!(part01(INPUT), 0)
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
