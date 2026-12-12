use common::Vec2i;
use std::collections::{VecDeque, HashSet};
use std::ops::{BitAnd, BitOr, BitOrAssign, Not};

const ABOVE: Vec2i = Vec2i { x: 0, y: -1 };
const BELOW: Vec2i = Vec2i { x: 0, y: 1 };
const LEFT: Vec2i  = Vec2i { x: -1, y: 0 };
const RIGHT: Vec2i = Vec2i { x: 1, y: 0 };

const OFFSETS: [Vec2i; 4] = [ABOVE, BELOW, LEFT, RIGHT];

pub fn part01(input: &str) -> usize {
    let mut grid = parse_input(input);
    let mut queue = VecDeque::new();

    // queue every grid idx that is a damaged tile
    let starting_coords = grid.arr
        .iter()
        .enumerate()
        .filter_map(|(idx, tile)| {
            if *tile == Tile::Damaged {
                return Some(idx);
            }
            None
        });
    queue.extend(starting_coords);


    while let Some(idx) = queue.pop_front() {
        let tile = grid.arr[idx];

        if tile != Tile::Damaged {
            continue;
        }

        if let Some(replacement) = grid.resolve_replacement(idx) {
            grid.arr[idx] = replacement;
            queue.extend(grid.damaged_neighbors(idx))
        }
    }

    /*
    check process:
      if tile is not damaged, skip
      calculate Option<tile type> from 4 neighbors
      if some: replace tile in grid and queue any damaged neighbors, otherwise requeue
    */
    calc_print_cost(&grid)
}

pub fn part02(input: &str) -> usize {
    let _ = input;
    0
}

fn parse_input(input: &str) -> Grid {
    let mut arr = Vec::new();
    let width = input.lines().next().unwrap().len();
    let height = input.lines().count();

    for line in input.lines() {
        arr.extend(line.chars().map(|c| Tile::from_char(c).unwrap()));
    }

    assert_eq!(width * height, arr.len());

    Grid { arr, width, height }
}

fn calc_print_cost(grid: &Grid) -> usize {
    grid.arr
        .iter()
        .enumerate()
        .map(|(idx, tile)| {
            let offset = Vec2i::from_usize(idx % grid.width, idx / grid.width);
            tile.print_cost(offset)
        })
        .sum()
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct Connections(u8);

impl Connections {
    const NONE: Self  = Self(0b0000);
    const UP: Self    = Self(0b0001);
    const DOWN: Self  = Self(0b0010);
    const LEFT: Self  = Self(0b0100);
    const RIGHT: Self = Self(0b1000);

    fn contains(self, other: Self) -> bool {
        self & other == other
    }

    fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl BitOr for Connections {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for Connections {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl BitAnd for Connections {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl Not for Connections {
    type Output = Self;

    fn not(self) -> Self::Output {
        Self(!self.0 & 0b1111)
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    TLCorner,
    TRCorner,
    BLCorner,
    BRCorner,
}

impl Tile {
    fn from_char(c: char) -> Option<Tile> {
        match c {
            '#' => Some(Tile::Obstruction),
            '.' => Some(Tile::Damaged),
            '|' => Some(Tile::Vertical),
            '-' => Some(Tile::Horizontal),
            'F' => Some(Tile::TLCorner),
            '7' => Some(Tile::TRCorner),
            'L' => Some(Tile::BLCorner),
            'J' => Some(Tile::BRCorner),
            _ => None,
        }
    }

    fn print_cost(&self, offset: Vec2i) -> usize {
        assert!(offset.x >= 0 && offset.y >= 0);
        let x = offset.x as usize;
        let y = offset.y as usize;

        let tile_cost = match self {
            Tile::Obstruction => 0,
            Tile::Damaged => 0,
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::TLCorner => 5,
            Tile::TRCorner => 7,
            Tile::BLCorner => 11,
            Tile::BRCorner => 13,
        };

        let position_factor = 1 + y * 1 + x * 1000;

        tile_cost * position_factor
    }

    fn traces() -> [Self; 6] {
        [
            Tile::Vertical,
            Tile::Horizontal,
            Tile::TLCorner,
            Tile::TRCorner,
            Tile::BLCorner,
            Tile::BRCorner
        ]
    }

    fn get_connections(self) -> Connections {
        use Connections as C;

        match self {
            Tile::Vertical => C::UP | C::DOWN,
            Tile::Horizontal => C::LEFT | C::RIGHT,
            Tile::TLCorner => C::DOWN | C::RIGHT,
            Tile::TRCorner => C::DOWN | C::LEFT,
            Tile::BLCorner => C::UP | C::RIGHT,
            Tile::BRCorner => C::UP | C::LEFT,
            Tile::Obstruction | Tile::Damaged => C::NONE,
        }
    }
}

/// A square grid view into a 1d array
#[derive(Debug)]
struct Grid {
    arr: Vec<Tile>,
    width: usize,
    height: usize,
}

impl Grid {
    fn at_coord(&self, coord: Vec2i) -> Tile {
        assert!(coord.x >= 0 && coord.y >= 0);
        let x = coord.x as usize;
        let y = coord.y as usize;
        self.at_raw_coord(x, y)
    }

    fn at_idx(&self, idx: usize) -> Tile {
        self.arr[idx]
    }

    fn at_raw_coord(&self, x: usize, y: usize) -> Tile {
        self.at_idx(y * self.width + x)
    }

    fn idx_to_coord(&self, idx: usize) -> Vec2i {
        assert!(idx < self.arr.len());
        let x = idx % self.width;
        let y = idx / self.width;
        Vec2i::from_usize(x, y)
    }

    fn coord_to_idx(&self, coord: Vec2i) -> Option<usize> {
        if (0..(self.width as isize)).contains(&coord.x)
            && (0..(self.height as isize)).contains(&coord.y) {
            return Some(coord.y as usize * self.width + coord.x as usize)
        }
        None
    }

    /// Given an index into grid, determine if there is a unique trace-type Tile that can
    /// occupy that space and return it
    fn resolve_replacement(&self, idx: usize) -> Option<Tile> {
        let coord = self.idx_to_coord(idx);
        let [above, below, left, right] = OFFSETS
            .map(|offset| {
                self.coord_to_idx(coord + offset)
                    // .filter(|&idx| self.arr[idx] != Tile::Damaged)
                    .map(|idx| self.at_idx(idx))
            });

        use Connections as C;

        let neighbors = [
            (above, C::UP, C::DOWN),
            (below, C::DOWN, C::UP),
            (left, C::LEFT, C::RIGHT),
            (right, C::RIGHT, C::LEFT),
        ];

        let mut required = C::NONE;
        let mut forbidden = C::NONE;

        for (neighbor, center_direction, neighbor_direction) in neighbors {
            match neighbor {
                // Unknown connection: don't constrain this direction.
                Some(Tile::Damaged) => {}
                // Blocked direction: center cannot connect this way.
                Some(Tile::Obstruction) | None => { forbidden |= center_direction }
                // Known trace: center must agree with its connection.
                Some(tile) => {
                    if tile.get_connections().contains(neighbor_direction) {
                        required |= center_direction;
                    } else {
                        forbidden |= center_direction;
                    }
                }
            }
        }

        let potentials = Tile::traces()
            .into_iter()
            .filter(|tile| {
                let connections = tile.get_connections();

                connections.contains(required)
                    && (connections & forbidden) == C::NONE
            })
            .collect::<Vec<_>>();


        if potentials.len() == 1 {
            potentials.first().cloned()
        } else {
            None
        }
    }

    fn neighbors(&self, idx: usize) -> Vec<usize> {
        let coord = self.idx_to_coord(idx);

        OFFSETS
            .iter()
            .filter_map(|offset| self.coord_to_idx(coord + *offset))
            .collect()
    }

    fn damaged_neighbors(&self, idx: usize) -> Vec<usize> {
        self.neighbors(idx)
            .iter()
            .filter(|n| self.arr[**n] == Tile::Damaged)
            .cloned()
            .collect()
    }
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

    #[test]
    fn print_example() {
        let grid = parse_input(PRINT_EXAMPLE);
        assert_eq!(calc_print_cost(&grid), 50104)
    }

    #[test]
    fn parse_print_example() {
        let grid = parse_input(PRINT_EXAMPLE);
        let expected = vec![
            Tile::TLCorner, Tile::Horizontal, Tile::TRCorner,
            Tile::Vertical, Tile::Obstruction, Tile::Vertical,
            Tile::BLCorner, Tile::Horizontal, Tile::BRCorner,
        ];

        assert_eq!(grid.arr, expected);
    }

    #[test]
    fn resolving_replacements() {
        let mut grid = parse_input(EXAMPLE);

        assert!(grid.resolve_replacement(0).is_some_and(|tile| tile == Tile::TLCorner));
        assert!(grid.resolve_replacement(2).is_some_and(|tile| tile == Tile::TRCorner));

        grid.arr[0] = Tile::TLCorner;
        grid.arr[2] = Tile::TRCorner;

        assert!(grid.resolve_replacement(1).is_some_and(|tile| tile == Tile::Horizontal));
        assert_eq!(grid.resolve_replacement(27), None);
    }
}
