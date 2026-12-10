use std::cmp::min;
use common::Vec2i;

pub fn part01(input: &str) -> usize {
    let grid_map = input.lines().map(|line| {
        line.chars().map(|ch| {
            ch == '#'
        }).collect::<Vec<_>>()
    }).collect::<Vec<_>>();

    let mut square_count = 0usize;

    // input should be squared
    assert_eq!(grid_map[0].len(), grid_map.len());

    let map_side_len = grid_map.len();

    // for each index that contains a #, create square of side length 1 to map_side_len

    for i in 0..map_side_len {
        for j in 0..map_side_len {
            let anchor = Vec2i::from_usize(i, j);

            if !is_tree(anchor, &grid_map) {
                continue;
            }

            for s in 1..min(map_side_len - j, map_side_len - i) {
                let candidate = Square::of_size(anchor, s);

                if !candidate.in_bounds(&grid_map) {
                    break;
                }

                if candidate.is_tree_grid(&grid_map) {
                    square_count += 1;
                }
            }
        }
    }

    square_count
}

pub fn part02(input: &str) -> usize {
    let grid_map = input.lines().map(|line| {
        line.chars().map(|ch| {
            ch == '#'
        }).collect::<Vec<_>>()
    }).collect::<Vec<_>>();

    let mut square_count = 0usize;
    let mut squares = Vec::new();

    // input should be squared
    assert_eq!(grid_map[0].len(), grid_map.len());

    let map_side_len = grid_map.len();

    // for each index that contains a #, create square of side length 1 to map_side_len

    for i in 0..map_side_len {
        for j in 0..map_side_len {
            let anchor = Vec2i::from_usize(j, i);

            if !is_tree(anchor, &grid_map) {
                continue;
            }

            for y in 0..map_side_len {
                for x in 1..map_side_len {
                    let offset = Vec2i::new(x as isize, -1 * y as isize);
                    let candidate = Square::from_rotated(anchor, offset);

                    if !candidate.in_bounds(&grid_map) {
                        continue;
                    }

                    if candidate.is_tree_grid(&grid_map) {
                        squares.push(candidate);
                        square_count += 1;
                    }
                }
            }
        }
    }

    square_count
}

fn in_bounds(vec: Vec2i, square_grid: &Vec<Vec<bool>>) -> bool {
    (0..square_grid.len() as isize).contains(&vec.x)
        && (0..square_grid.len() as isize).contains(&vec.y)
}

fn is_tree(vec: Vec2i, square_grid: &Vec<Vec<bool>>) -> bool {
    in_bounds(vec, square_grid)
        && square_grid[vec.y as usize][vec.x as usize]
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
struct Square {
    top_left: Vec2i,
    top_right: Vec2i,
    bottom_left: Vec2i,
    bottom_right: Vec2i,
}

impl Square {
    fn new(top_left: Vec2i, top_right: Vec2i, bottom_left: Vec2i, bottom_right: Vec2i) -> Self {
        Square { top_left, top_right, bottom_left, bottom_right }
    }

    fn of_size(anchor: Vec2i, side_len: usize) -> Square {
        let side = side_len as isize;
        Square::new(
            anchor,
            Vec2i { x: anchor.x + side, y: anchor.y},
            Vec2i { x: anchor.x + side, y: anchor.y + side},
            Vec2i { x: anchor.x, y: anchor.y + side}
        )
    }

    fn from_rotated(anchor: Vec2i, offset: Vec2i) -> Square {
        // A    B
        //
        // C    D

        let a = anchor;
        let b = anchor + offset;

        // cos * x + sin * y, sin * x + -cos * y
        let offset_270 = Vec2i::new(-offset.y, offset.x);
        let c = anchor + offset_270;
        let d = c + offset;

        Square::new(a, b, c, d)
    }

    fn in_bounds(&self, square_grid: &Vec<Vec<bool>>) -> bool {
        in_bounds(self.top_left, square_grid)
            && in_bounds(self.top_right, square_grid)
            && in_bounds(self.bottom_left, square_grid)
            && in_bounds(self.bottom_right, square_grid)
    }

    fn is_tree_grid(&self, square_grid: &Vec<Vec<bool>>) -> bool {
        self.in_bounds(square_grid)
            && is_tree(self.top_left, square_grid)
            && is_tree(self.top_right, square_grid)
            && is_tree(self.bottom_left, square_grid)
            && is_tree(self.bottom_right, square_grid)
    }
}

#[cfg(test)]
mod day03_tests {
    use super::*;

    const EXAMPLE1: &str = include_str!("../inputs/example1.txt");
    const EXAMPLE2: &str = include_str!("../inputs/example2.txt");
    const EXAMPLE3: &str = include_str!("../inputs/example3.txt");
    const EXAMPLE4: &str = include_str!("../inputs/example4.txt");
    const EXAMPLE5: &str = include_str!("../inputs/example5.txt");
    const EXAMPLE6: &str = include_str!("../inputs/example6.txt");
    const EXAMPLE7: &str = include_str!("../inputs/example7.txt");
    const EXAMPLE8: &str = include_str!("../inputs/example8.txt");
    const EXAMPLE9: &str = include_str!("../inputs/example9.txt");
    const EXAMPLE10: &str = include_str!("../inputs/example10.txt");
    const EXAMPLE11: &str = include_str!("../inputs/example11.txt");
    const EXAMPLE12: &str = include_str!("../inputs/example12.txt");
    const EXAMPLE13: &str = include_str!("../inputs/example13.txt");
    const EXAMPLE14: &str = include_str!("../inputs/example14.txt");
    const EXAMPLE15: &str = include_str!("../inputs/example15.txt");
    const EXAMPLE16: &str = include_str!("../inputs/example16.txt");
    const EXAMPLE17: &str = include_str!("../inputs/example17.txt");
    const EXAMPLE18: &str = include_str!("../inputs/example18.txt");
    const INPUT: &str = include_str!("../inputs/input.txt");

    #[test]
    fn part01_example1() {
        assert_eq!(part01(EXAMPLE1), 1)
    }

    #[test]
    fn part01_example2() {
        assert_eq!(part01(EXAMPLE2), 1)
    }

    #[test]
    fn part01_example3() {
        assert_eq!(part01(EXAMPLE3), 1)
    }

    #[test]
    fn part01_example4() {
        assert_eq!(part01(EXAMPLE4), 1)
    }

    #[test]
    fn part01_example5() {
        assert_eq!(part01(EXAMPLE5), 2)
    }

    #[test]
    fn part01_example6() {
        assert_eq!(part01(EXAMPLE6), 2)
    }

    #[test]
    fn part01_example7() {
        assert_eq!(part01(EXAMPLE7), 2)
    }

    #[test]
    fn part01_example8() {
        assert_eq!(part01(EXAMPLE8), 2)
    }

    #[test]
    fn part01_example9() {
        assert_eq!(part01(EXAMPLE9), 5)
    }

    #[test]
    fn part01_example10() {
        assert_eq!(part01(EXAMPLE10), 30)
    }

    #[test]
    fn part01_input() {
        assert_eq!(part01(INPUT), 415)
    }

    #[test]
    fn part02_example11() {
        assert_eq!(part02(EXAMPLE11), 1)
    }

    #[test]
    fn part02_example12() {
        assert_eq!(part02(EXAMPLE12), 1)
    }

    #[test]
    fn part02_example13() {
        assert_eq!(part02(EXAMPLE13), 1)
    }

    #[test]
    fn part02_example14() {
        assert_eq!(part02(EXAMPLE14), 1)
    }

    #[test]
    fn part02_example15() {
        assert_eq!(part02(EXAMPLE15), 6)
    }

    #[test]
    fn part02_example16() {
        assert_eq!(part02(EXAMPLE16), 6)
    }

    #[test]
    fn part02_example17() {
        assert_eq!(part02(EXAMPLE17), 5)
    }

    #[test]
    fn part02_example18() {
        assert_eq!(part02(EXAMPLE18), 196)
    }

    #[test]
    fn part02_input() {
        assert_eq!(part02(INPUT), 2553)
    }
}