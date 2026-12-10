use std::ops;
use std::collections::{HashMap};
use crate::Operation::{Between, Located, Offset};
use common::Vec2i;

pub fn part01(input: &str) -> Vec2i {
    find_coords(input, "SHOVEL")
}

pub fn part02(input: &str) -> Vec2i {
    find_coords(input, "X")
}

fn find_coords(input: &str, target: &str) -> Vec2i {
    let mut ops = parse_input(input);
    let mut stack: Vec<&str> = Vec::new();

    // goal is to find where target is located
    // convert every relevant op in ops into an Operation::Located

    stack.push(target);

    while let Some(target) = stack.last() {
        let op = &ops[target];
        match op {
            Between(lhs, rhs) => {
                match (ops[lhs], ops[rhs]) {
                    (Located(l_loc), Located(r_loc)) => {
                        let location = (l_loc + r_loc) / 2;
                        let _ = &ops.insert(target, Located(location));
                        stack.pop();
                    },
                    (Located(_), _) => {
                        stack.push(rhs)
                    }
                    (_, Located(_)) => {
                        stack.push(lhs)
                    },
                    _ => {
                        stack.extend([lhs, rhs]);
                    }
                }
            }
            Offset(source, offset) => {
                match ops[source] {
                    Located(source_loc) => {
                        let _ = &ops.insert(target, Located(source_loc + *offset));
                        stack.pop();
                    }
                    _ => {
                        stack.push(source);
                    }
                }
            }
            _ => {
                unreachable!()
            }
        }
    }

    match ops[target] {
        Located(vec) => vec,
        _ => unreachable!(),
    }
}

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
enum Operation<'a> {
    Located(Vec2i),
    Offset(&'a str, Vec2i),
    Between(&'a str, &'a str),
}

fn parse_input(input: &str) -> HashMap<&str, Operation<'_>> {
    let mut ops = HashMap::new();

    for line in input.lines() {
        let words = line.split_whitespace().collect::<Vec<_>>();
        let vertex = words[0];

        let operation = match words[2] {
            "at" => Operation::Located(Vec2i::from_str(words[3])),
            "between" => Operation::Between(words[3], words[5]),
            _ => Operation::Offset(words[4], Vec2i::from_str(words[2])),
        };

        ops.insert(vertex, operation);
    }

    ops
}

#[cfg(test)]
mod day07_tests {
    use crate::Operation::{Located, Offset, Between};
    use super::*;

    const EXAMPLE: &str = include_str!("../inputs/example.txt");
    const INPUT: &str = include_str!("../inputs/input.txt");

    #[test]
    fn part01_example() {
        assert_eq!(part01(EXAMPLE), Vec2i::new(10185,13797))
    }

    #[test]
    fn part01_input() {
        assert_eq!(part01(INPUT), Vec2i::new(11800,11207))
    }

    #[test]
    fn part02_input() {
        assert_eq!(part02(INPUT), Vec2i::new(0,0))
    }

    #[test]
    fn parse_example() {
        let ops = parse_input(EXAMPLE);

        let expected = HashMap::from([
            ("A", Located(Vec2i::new(10606,13707))),
            ("B", Offset("A", Vec2i::new(17,-161))),
            ("C", Offset("D", Vec2i::new(-91,60))),
            ("E", Located(Vec2i::new(10379,13888))),
            ("G", Offset("H", Vec2i::new(0,0))),
            ("SHOVEL", Between("F", "C")),
            ("F", Located(Vec2i::new(9960,13817))),
            ("D", Between("E", "B")),
        ]);

        assert_eq!(ops, expected);
    }
}
