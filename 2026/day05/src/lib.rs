use std::collections::HashSet;

pub fn part01(input: &str) -> usize {
    let ops = parse_to_ops(input);
    let starting_state = "0";

    let mut reachable_nums: HashSet<usize> = HashSet::new();

    for op in &ops {
        let result = op.execute(String::from(starting_state));
        reachable_nums.insert(result.parse::<usize>().unwrap());
    }
    
    for op in &ops {
        let result = op.execute(String::from(starting_state));
        for op in &ops {
            let result = op.execute(result.clone());
            reachable_nums.insert(result.parse::<usize>().unwrap());
        }
    }

    for op in &ops {
        let result = op.execute(String::from(starting_state));
        for op in &ops {
            let result = op.execute(result.clone());
            for op in &ops {
                let result = op.execute(result.clone());
                reachable_nums.insert(result.parse::<usize>().unwrap());
            }
        }
    }

    reachable_nums.iter().sum()
}

pub fn part02(input: &str) -> usize {
    let _ = input;
    0
}

#[derive(Clone, Copy)]
enum Op {
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Octal,
    Bksp
}

impl Op {
    fn execute(&self, s: String) -> String {
        match *self {
            Op::Append(n) => append(s, n),
            Op::Mul(n) => mul(s, n),
            Op::Div(n) => div(s, n),
            Op::Replace(lhs, rhs) => replace(s, lhs, rhs),
            Op::Octal => octal(s),
            Op::Bksp => bksp(s),
        }
    }
}

fn parse_to_ops(input: &str) -> Vec<Op> {
    input
        .split(' ')
        .map(|s| {
            assert!(s.len() >= 3);
            let raw_op = &s[1..s.len() - 1];

            if raw_op == "oct" {
                return Op::Octal;
            } else if raw_op == "bksp" {
                return Op::Bksp;
            } else if raw_op.starts_with('*') {
                let scalar = raw_op[1..].parse::<usize>().unwrap();
                return Op::Mul(scalar);
            } else if raw_op.starts_with('/') {
                let scalar = raw_op[1..].parse::<usize>().unwrap();
                return Op::Div(scalar);
            } else if raw_op.len() == 4 {
                let lhs = raw_op[..1].parse::<usize>().unwrap();
                let rhs = raw_op[3..].parse::<usize>().unwrap();
                return Op::Replace(lhs, rhs);
            }
            let lhs = raw_op.parse::<usize>().unwrap();
            Op::Append(lhs)
        })
        .collect::<Vec<_>>()
}

// =========================================
// Ops

fn append(source: String, value: usize) -> String {
    if source == "0" {
        return value.to_string();
    }
    source + &value.to_string()
}

fn mul(source: String, value: usize) -> String {
    let source_val = source.parse::<usize>().unwrap();
    (source_val * value).to_string()
}

fn div(source: String, value: usize) -> String {
    let source_val = source.parse::<usize>().unwrap();
    (source_val / value).to_string()
}

fn replace(source: String, lhs: usize, rhs: usize) -> String {
    let l = lhs.to_string();
    let r = rhs.to_string();
    source.replace(&l, &r)
}

fn octal(source: String) -> String {
    let value = source.parse::<usize>().unwrap();
    format!("{value:o}")
}

fn bksp(source: String) -> String {
    if source.len() == 1 {
        return String::from("0");
    }
    source[0..source.len() - 1].to_string()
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
        assert_eq!(part02(EXAMPLE), 0)
    }

    #[test]
    fn part02_input() {
        assert_eq!(part02(INPUT), 0)
    }
}
