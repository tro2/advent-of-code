use std::ops;

/// Takes the given newline-separated str and parses a usize list from it
pub fn usize_vec_from_str(input: &str) -> Vec<usize> {
    input
        .split('\n')
        .filter_map(|x| x.parse::<usize>().ok())
        .collect::<Vec<usize>>()
}

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
pub struct Vec2i {
    pub x: isize,
    pub y: isize,
}

impl Vec2i {
    pub fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }

    pub fn from_str(src: &str) -> Self {
        let (x, y) = src
            .split_once(",")
            .unwrap();
        Self { x: x.parse().unwrap(), y: y.parse().unwrap() }
    }

    pub fn from_usize(x: usize, y: usize) -> Self {
        Self { x: x as isize, y: y as isize }
    }
}

impl ops::Add<Vec2i> for Vec2i {
    type Output = Vec2i;
    fn add(self, rhs: Vec2i) -> Self::Output {
        Self::Output {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl ops::Sub<Vec2i> for Vec2i {
    type Output = Vec2i;
    fn sub(self, rhs: Vec2i) -> Self::Output {
        Self::Output {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl ops::Mul<isize> for Vec2i {
    type Output = Vec2i;
    fn mul(self, rhs: isize) -> Self::Output {
        Self::Output {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl ops::Div<isize> for Vec2i {
    type Output = Vec2i;
    fn div(self, rhs: isize) -> Self::Output {
        Self::Output { x: self.x / rhs, y: self.y / rhs }
    }
}
