fn part01(input: &str) -> usize {
    let _board = Board::parse(input).expect("input is consistent");
    0
}

fn part02(input: &str) -> usize {
    let _ = input;
    0
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Edge {
    Unknown,
    Off,
    On,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

    fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Contradiction;

#[derive(Clone, Debug)]
struct Board {
    h: usize,
    w: usize,
    obstacle: Vec<bool>,
    // Horizontal edges (between (r,c) and (r,c+1)) occupy `0..h*(w+1)`, indexed
    // `r*(w+1) + c` with c in 0..=w. Vertical edges (between (r,c) and (r+1,c))
    // follow at offset `h*(w+1)`, indexed `r*w + c` with r in 0..=h.
    edges: Vec<Edge>,
}

impl Board {
    fn parse(input: &str) -> Result<Board, Contradiction> {
        let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let h = rows.len();
        let w = rows.first().map_or(0, |r| r.len());

        let mut board = Board {
            h,
            w,
            obstacle: vec![false; h * w],
            edges: vec![Edge::Unknown; h * (w + 1) + (h + 1) * w],
        };

        for r in 0..h {
            board.edges[r * (w + 1)] = Edge::Off;
            board.edges[r * (w + 1) + w] = Edge::Off;
        }
        let v_off = h * (w + 1);
        for c in 0..w {
            board.edges[v_off + c] = Edge::Off;
            board.edges[v_off + h * w + c] = Edge::Off;
        }

        for (r, row) in rows.iter().enumerate() {
            for (c, &ch) in row.iter().enumerate() {
                let cell = r * w + c;
                let on: &[Dir] = match ch {
                    b'#' => {
                        board.obstacle[cell] = true;
                        &[]
                    }
                    b'.' => continue,
                    b'|' => &[Dir::Up, Dir::Down],
                    b'-' => &[Dir::Left, Dir::Right],
                    b'F' => &[Dir::Down, Dir::Right],
                    b'7' => &[Dir::Down, Dir::Left],
                    b'L' => &[Dir::Up, Dir::Right],
                    b'J' => &[Dir::Up, Dir::Left],
                    other => panic!("unexpected tile {:?}", other as char),
                };
                for d in Dir::ALL {
                    let state = if on.contains(&d) { Edge::On } else { Edge::Off };
                    board.set(cell, d, state)?;
                }
            }
        }

        Ok(board)
    }

    fn height(&self) -> usize {
        self.h
    }

    fn width(&self) -> usize {
        self.w
    }

    fn is_obstacle(&self, cell: usize) -> bool {
        self.obstacle[cell]
    }

    fn edge_index(&self, cell: usize, d: Dir) -> usize {
        let (r, c) = (cell / self.w, cell % self.w);
        let v_off = self.h * (self.w + 1);
        match d {
            Dir::Left => r * (self.w + 1) + c,
            Dir::Right => r * (self.w + 1) + c + 1,
            Dir::Up => v_off + r * self.w + c,
            Dir::Down => v_off + (r + 1) * self.w + c,
        }
    }

    fn get(&self, cell: usize, d: Dir) -> Edge {
        self.edges[self.edge_index(cell, d)]
    }

    /// Returns `Ok(true)` if the edge changed, `Ok(false)` if it already held
    /// `state`, and `Err` if it already held the opposite known state.
    fn set(&mut self, cell: usize, d: Dir, state: Edge) -> Result<bool, Contradiction> {
        debug_assert!(state != Edge::Unknown);
        let idx = self.edge_index(cell, d);
        match self.edges[idx] {
            current if current == state => Ok(false),
            Edge::Unknown => {
                self.edges[idx] = state;
                Ok(true)
            }
            _ => Err(Contradiction),
        }
    }

    /// The cell on the other side of the edge, or `None` at the board boundary.
    fn neighbor(&self, cell: usize, d: Dir) -> Option<usize> {
        let (r, c) = (cell / self.w, cell % self.w);
        match d {
            Dir::Up => r.checked_sub(1).map(|r| r * self.w + c),
            Dir::Down => (r + 1 < self.h).then(|| (r + 1) * self.w + c),
            Dir::Left => c.checked_sub(1).map(|c| r * self.w + c),
            Dir::Right => (c + 1 < self.w).then(|| r * self.w + c + 1),
        }
    }
}

#[cfg(test)]
mod day09_tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../inputs/example.txt");
    const PRINT_EXAMPLE: &str = include_str!("../inputs/print_example.txt");
    const EXAMPLE2: &str = include_str!("../inputs/example2.txt");
    const INPUT: &str = include_str!("../inputs/input.txt");

    fn count(board: &Board, state: Edge) -> usize {
        board.edges.iter().filter(|&&e| e == state).count()
    }

    #[test]
    fn parse_dimensions_and_obstacles() {
        let b = Board::parse(EXAMPLE).unwrap();
        assert_eq!((b.height(), b.width()), (6, 6));
        let obstacles: Vec<usize> = (0..36).filter(|&i| b.is_obstacle(i)).collect();
        assert_eq!(obstacles, vec![3, 33]);
    }

    #[test]
    fn edge_array_sizes() {
        let b = Board::parse(EXAMPLE).unwrap();
        assert_eq!(b.edges.len(), 6 * 7 + 7 * 6);
    }

    #[test]
    fn boundary_edges_are_off() {
        let b = Board::parse("...\n...").unwrap();
        for c in 0..3 {
            assert_eq!(b.get(c, Dir::Up), Edge::Off);
            assert_eq!(b.get(3 + c, Dir::Down), Edge::Off);
        }
        for r in 0..2 {
            assert_eq!(b.get(r * 3, Dir::Left), Edge::Off);
            assert_eq!(b.get(r * 3 + 2, Dir::Right), Edge::Off);
        }
        // 2 rows * 2 sides + 3 cols * 2 sides
        assert_eq!(count(&b, Edge::Off), 10);
        assert_eq!(count(&b, Edge::On), 0);
    }

    #[test]
    fn interior_edges_start_unknown() {
        let b = Board::parse("...\n...\n...").unwrap();
        for d in Dir::ALL {
            assert_eq!(b.get(4, d), Edge::Unknown);
        }
    }

    #[test]
    fn edges_are_shared_between_neighbors() {
        let mut b = Board::parse("...\n...\n...").unwrap();
        for cell in 0..9 {
            for d in Dir::ALL {
                if let Some(n) = b.neighbor(cell, d) {
                    assert_eq!(b.edge_index(cell, d), b.edge_index(n, d.opposite()));
                }
            }
        }
        assert_eq!(b.set(4, Dir::Right, Edge::On), Ok(true));
        assert_eq!(b.get(5, Dir::Left), Edge::On);
        assert_eq!(b.set(4, Dir::Down, Edge::Off), Ok(true));
        assert_eq!(b.get(7, Dir::Up), Edge::Off);
    }

    #[test]
    fn all_edge_indices_distinct_per_edge() {
        let b = Board::parse("....\n....\n....").unwrap();
        let mut seen = std::collections::HashSet::new();
        for cell in 0..12 {
            for d in Dir::ALL {
                seen.insert(b.edge_index(cell, d));
            }
        }
        assert_eq!(seen.len(), b.edges.len());
    }

    #[test]
    fn neighbor_at_borders() {
        let b = Board::parse("...\n...").unwrap();
        assert_eq!(b.neighbor(0, Dir::Up), None);
        assert_eq!(b.neighbor(0, Dir::Left), None);
        assert_eq!(b.neighbor(0, Dir::Right), Some(1));
        assert_eq!(b.neighbor(0, Dir::Down), Some(3));
        assert_eq!(b.neighbor(5, Dir::Down), None);
        assert_eq!(b.neighbor(5, Dir::Right), None);
        assert_eq!(b.neighbor(5, Dir::Up), Some(2));
        assert_eq!(b.neighbor(5, Dir::Left), Some(4));
    }

    #[test]
    fn fixed_tiles_seed_edges() {
        let b = Board::parse("F7\nLJ").unwrap();
        let expect = [
            (0, [Dir::Down, Dir::Right]),
            (1, [Dir::Down, Dir::Left]),
            (2, [Dir::Up, Dir::Right]),
            (3, [Dir::Up, Dir::Left]),
        ];
        for (cell, on) in expect {
            for d in Dir::ALL {
                let want = if on.contains(&d) { Edge::On } else { Edge::Off };
                assert_eq!(b.get(cell, d), want, "cell {cell} {d:?}");
            }
        }
    }

    #[test]
    fn straight_tiles_seed_edges() {
        let b = Board::parse(".-.").unwrap();
        assert_eq!(b.get(1, Dir::Left), Edge::On);
        assert_eq!(b.get(1, Dir::Right), Edge::On);
        assert_eq!(b.get(1, Dir::Up), Edge::Off);
        assert_eq!(b.get(1, Dir::Down), Edge::Off);
        // the neighbors see the shared edges as On
        assert_eq!(b.get(0, Dir::Right), Edge::On);
        assert_eq!(b.get(2, Dir::Left), Edge::On);

        let b = Board::parse(".\n|\n.").unwrap();
        assert_eq!(b.get(1, Dir::Up), Edge::On);
        assert_eq!(b.get(1, Dir::Down), Edge::On);
        assert_eq!(b.get(1, Dir::Left), Edge::Off);
        assert_eq!(b.get(1, Dir::Right), Edge::Off);
        assert_eq!(b.get(0, Dir::Down), Edge::On);
        assert_eq!(b.get(2, Dir::Up), Edge::On);
    }

    #[test]
    fn obstacle_turns_neighbor_edges_off() {
        let b = Board::parse(".#.").unwrap();
        assert!(b.is_obstacle(1));
        for d in Dir::ALL {
            assert_eq!(b.get(1, d), Edge::Off);
        }
        assert_eq!(b.get(0, Dir::Right), Edge::Off);
        assert_eq!(b.get(2, Dir::Left), Edge::Off);
    }

    #[test]
    fn set_reports_change_and_contradiction() {
        let mut b = Board::parse("...\n...").unwrap();
        assert_eq!(b.set(0, Dir::Right, Edge::On), Ok(true));
        assert_eq!(b.set(0, Dir::Right, Edge::On), Ok(false));
        assert_eq!(b.set(1, Dir::Left, Edge::On), Ok(false));
        assert_eq!(b.set(1, Dir::Left, Edge::Off), Err(Contradiction));
        assert_eq!(b.set(0, Dir::Up, Edge::On), Err(Contradiction));
    }

    #[test]
    fn parse_detects_conflicts() {
        // F points right into an obstacle
        assert!(Board::parse("F#\n..").is_err());
        // F points down, but the cell below is a - (no up connection)
        assert!(Board::parse("F.\n-.").is_err());
        // a - on the border would point off the board
        assert!(Board::parse("-.").is_err());
        // consistent pair
        assert!(Board::parse("F7\nLJ").is_ok());
    }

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
