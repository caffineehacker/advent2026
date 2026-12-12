use std::ops::{Add, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Pos {
    pub x: i64,
    pub y: i64,
}

impl Pos {
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    pub const fn step(self, dir: Direction) -> Self {
        let d = dir.delta();
        Self {
            x: self.x + d.x,
            y: self.y + d.y,
        }
    }

    pub const fn neighbors4(self) -> [Self; 4] {
        [
            Self::new(self.x, self.y - 1),
            Self::new(self.x + 1, self.y),
            Self::new(self.x, self.y + 1),
            Self::new(self.x - 1, self.y),
        ]
    }

    pub const fn neighbors8(self) -> [Self; 8] {
        [
            Self::new(self.x - 1, self.y - 1),
            Self::new(self.x, self.y - 1),
            Self::new(self.x + 1, self.y - 1),
            Self::new(self.x - 1, self.y),
            Self::new(self.x + 1, self.y),
            Self::new(self.x - 1, self.y + 1),
            Self::new(self.x, self.y + 1),
            Self::new(self.x + 1, self.y + 1),
        ]
    }

    pub const fn manhattan_distance(self, other: Self) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }
}

impl Add for Pos {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Pos {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    pub const ALL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];

    pub const fn delta(self) -> Pos {
        match self {
            Self::Up => Pos::new(0, -1),
            Self::Right => Pos::new(1, 0),
            Self::Down => Pos::new(0, 1),
            Self::Left => Pos::new(-1, 0),
        }
    }

    pub const fn turn_right(self) -> Self {
        match self {
            Self::Up => Self::Right,
            Self::Right => Self::Down,
            Self::Down => Self::Left,
            Self::Left => Self::Up,
        }
    }

    pub const fn turn_left(self) -> Self {
        match self {
            Self::Up => Self::Left,
            Self::Left => Self::Down,
            Self::Down => Self::Right,
            Self::Right => Self::Up,
        }
    }

    pub const fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Right => Self::Left,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    pub width: i64,
    pub height: i64,
    cells: Vec<T>,
}

impl Grid<char> {
    pub fn from_char_str(input: &str) -> Self {
        Self::from_str_mapped(input, |c| c)
    }
}

impl<T: Copy> Grid<T> {
    pub fn with_initial_value(width: i64, height: i64, init_value: T) -> Self {
        Self {
            width,
            height,
            cells: [init_value].repeat((height * width) as usize),
        }
    }
}

impl<T> Grid<T> {
    pub fn from_str_mapped(input: &str, mut f: impl FnMut(char) -> T) -> Self {
        let lines: Vec<&str> = input.lines().filter(|l| !l.is_empty()).collect();
        let height = lines.len() as i64;
        let width = lines.first().map_or(0, |l| l.chars().count()) as i64;
        let mut cells = Vec::with_capacity((width * height) as usize);

        for line in lines {
            for ch in line.chars() {
                cells.push(f(ch));
            }
        }

        Self {
            width,
            height,
            cells,
        }
    }

    pub fn in_bounds(&self, pos: Pos) -> bool {
        pos.x >= 0 && pos.x < self.width && pos.y >= 0 && pos.y < self.height
    }

    fn index(&self, pos: Pos) -> Option<usize> {
        if self.in_bounds(pos) {
            Some((pos.y * self.width + pos.x) as usize)
        } else {
            None
        }
    }

    pub fn get(&self, pos: Pos) -> Option<&T> {
        self.index(pos).map(|i| &self.cells[i])
    }

    pub fn get_mut(&mut self, pos: Pos) -> Option<&mut T> {
        self.index(pos).map(|i| &mut self.cells[i])
    }

    pub fn iter_positions(&self) -> impl Iterator<Item = (Pos, &T)> {
        self.cells.iter().enumerate().map(move |(i, val)| {
            let i = i as i64;
            (Pos::new(i % self.width, i / self.width), val)
        })
    }

    pub fn find(&self, predicate: impl Fn(&T) -> bool) -> Option<Pos> {
        self.iter_positions()
            .find(|(_, v)| predicate(v))
            .map(|(p, _)| p)
    }

    pub fn map<U>(&self, map_fn: impl Fn(Pos, &T) -> U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            cells: self
                .cells
                .iter()
                .enumerate()
                .map(move |(i, val)| {
                    let i = i as i64;
                    map_fn(Pos::new(i % self.width, i / self.width), val)
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_and_pos_basics() {
        let grid = Grid::from_char_str("ab\ncd");
        assert_eq!(grid.width, 2);
        assert_eq!(grid.height, 2);
        assert_eq!(grid.get(Pos::new(1, 0)), Some(&'b'));
        assert_eq!(grid.get(Pos::new(2, 0)), None);
        assert_eq!(grid.find(|&c| c == 'c'), Some(Pos::new(0, 1)));

        let p = Pos::new(0, 1).step(Direction::Right);
        assert_eq!(grid.get(p), Some(&'d'));
        assert_eq!(p.manhattan_distance(Pos::new(0, 0)), 2);
    }
}
