use std::collections::{VecDeque, HashSet};

pub fn part01(input: &str) -> usize {
    let ops = parse_to_ops(input);
    let starting_state = 0usize;
    let mut reachable_nums = HashSet::from([starting_state]);

    // Iterates over the numbers reachable after 0, 1, and 2 button presses
    for _ in 0..3 {
        for num in  reachable_nums.iter().copied().collect::<Vec<usize>>() {
            for op in &ops {
                reachable_nums.insert(op.execute(num));
            }
        }
    }

    reachable_nums.iter().sum()
}

pub fn part02(input: &str) -> usize {
    // construct a graph, keeping track of nodes found (numbers)
    // do a BFS to construct, adding each edge to the queue for when the state doesn't result in a
    // node already seen, and when the state doesn't turn into a no-op (more than 4 digits)
    let ops = parse_to_ops(input);
    let starting_state = 0usize;
    let mut reachable_nums = HashSet::<usize>::new();
    let mut queue = VecDeque::<usize>::new();

    reachable_nums.insert(starting_state);
    queue.push_back(starting_state);

    while let Some(num) = queue.pop_front() {
        for op in &ops {
            let result = op.execute(num);

            if reachable_nums.insert(result) {
                queue.push_back(result)
            }
        }
    }

    reachable_nums
        .iter()
        .sum()
}

enum Op {
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Octal,
    Bksp
}

impl Op {
    fn execute(&self, state: usize) -> usize {
        match *self {
            Op::Append(n) => append(state, n),
            Op::Mul(n) => mul(state, n),
            Op::Div(n) => div(state, n),
            Op::Replace(lhs, rhs) => replace(state, lhs, rhs),
            Op::Octal => octal(state),
            Op::Bksp => bksp(state),
        }
    }
}

fn parse_to_ops(input: &str) -> Vec<Op> {
    input
        .split(' ')
        .map(|s| &s[1..s.len() - 1])
        .map(|raw_op| {
            match raw_op {
                "oct" => Op::Octal,
                "bksp" => Op::Bksp,
                s if s.starts_with('*') => Op::Mul(s[1..].parse().unwrap()),
                s if s.starts_with('/') => Op::Div(s[1..].parse().unwrap()),
                s if s.len() == 4 => {
                    let lhs = s[..1].parse().unwrap();
                    let rhs = s[3..].parse().unwrap();
                    Op::Replace(lhs, rhs)
                }
                s => Op::Append(s.parse().unwrap()),
            }
        })
        .collect::<Vec<_>>()
}

// =========================================
// Ops

fn append(source: usize, value: usize) -> usize {
    if let result = source * 10 + value && result <= 9999 {
        return result;
    }
    source
}

fn mul(source: usize, value: usize) -> usize {
    if let result = source * value && result <= 9999 {
        return result;
    }
    source
}

fn div(source: usize, value: usize) -> usize {
    source / value
}

fn replace(source: usize, lhs: usize, rhs: usize) -> usize {
    source
        .to_string()
        .replace(&lhs.to_string(), &rhs.to_string().as_str())
        .parse()
        .unwrap()
}

fn octal(source: usize) -> usize {
    if let octal = format!("{source:o}") && octal.len() <= 4 {
        return octal.parse().unwrap();
    }
    source
}

fn bksp(source: usize) -> usize {
    source / 10
}

#[cfg(test)]
mod day05_tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../inputs/example.txt");
    const INPUT: &str = include_str!("../inputs/input.txt");

    #[test]
    fn part01_example() {
        assert_eq!(part01(EXAMPLE), 4268)
    }

    #[test]
    fn part01_input() {
        assert_eq!(part01(INPUT), 21505)
    }

    #[test]
    fn part02_example() {
        assert_eq!(part02(EXAMPLE), 35332647)
    }

    #[test]
    fn part02_input() {
        assert_eq!(part02(INPUT), 39105514)
    }
}
