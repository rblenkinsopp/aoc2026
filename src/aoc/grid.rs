use std::ops::{Add, AddAssign, Deref, Index, IndexMut, Mul, Sub};
use std::simd::prelude::*;
use std::slice;

use crate::input::{BLOCK, Mask, MatchMask};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const UP: Point = Point::new(0, -1);
    pub const RIGHT: Point = Point::new(1, 0);
    pub const DOWN: Point = Point::new(0, 1);
    pub const LEFT: Point = Point::new(-1, 0);

    pub const ORTHOGONAL: [Point; 4] = [Point::UP, Point::RIGHT, Point::DOWN, Point::LEFT];

    pub const ADJACENT: [Point; 8] = [
        Point::new(0, -1),
        Point::new(1, -1),
        Point::new(1, 0),
        Point::new(1, 1),
        Point::new(0, 1),
        Point::new(-1, 1),
        Point::new(-1, 0),
        Point::new(-1, -1),
    ];

    #[inline]
    pub const fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }

    #[inline]
    pub const fn turn_right(self) -> Self {
        Point::new(-self.y, self.x)
    }

    #[inline]
    pub const fn turn_left(self) -> Self {
        Point::new(self.y, -self.x)
    }

    #[inline]
    pub const fn manhattan(self, other: Point) -> u32 {
        self.x.abs_diff(other.x) + self.y.abs_diff(other.y)
    }
}

impl Add for Point {
    type Output = Point;

    #[inline]
    fn add(self, other: Point) -> Point {
        Point::new(self.x + other.x, self.y + other.y)
    }
}

impl Sub for Point {
    type Output = Point;

    #[inline]
    fn sub(self, other: Point) -> Point {
        Point::new(self.x - other.x, self.y - other.y)
    }
}

impl Mul<i32> for Point {
    type Output = Point;

    #[inline]
    fn mul(self, scale: i32) -> Point {
        Point::new(self.x * scale, self.y * scale)
    }
}

impl AddAssign for Point {
    #[inline]
    fn add_assign(&mut self, other: Point) {
        *self = *self + other;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    pub const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Right,
        Direction::Down,
        Direction::Left,
    ];

    #[inline]
    pub const fn point(self) -> Point {
        match self {
            Direction::Up => Point::UP,
            Direction::Right => Point::RIGHT,
            Direction::Down => Point::DOWN,
            Direction::Left => Point::LEFT,
        }
    }

    #[inline]
    pub const fn opposite(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Right => Direction::Left,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
        }
    }

    #[inline]
    pub const fn turn_right(self) -> Self {
        match self {
            Direction::Up => Direction::Right,
            Direction::Right => Direction::Down,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Up,
        }
    }

    #[inline]
    pub const fn turn_left(self) -> Self {
        self.turn_right().opposite()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Directions<T>([T; 4]);

impl<T: Copy> Directions<T> {
    #[inline]
    pub const fn all(value: T) -> Self {
        Directions([value; 4])
    }
}

impl<T> Directions<T> {
    #[inline]
    pub fn from_fn(value: impl FnMut(Direction) -> T) -> Self {
        Directions(Direction::ALL.map(value))
    }

    #[inline]
    pub fn iter(&self) -> slice::Iter<'_, T> {
        self.0.iter()
    }
}

impl<T> Index<Direction> for Directions<T> {
    type Output = T;

    #[inline]
    fn index(&self, direction: Direction) -> &T {
        &self.0[direction as usize]
    }
}

impl<T> IndexMut<Direction> for Directions<T> {
    #[inline]
    fn index_mut(&mut self, direction: Direction) -> &mut T {
        &mut self.0[direction as usize]
    }
}

#[derive(Clone, Copy)]
struct Shape {
    width: usize,
    height: usize,
}

impl Shape {
    #[inline]
    fn stride(self) -> usize {
        self.width + 1
    }

    #[inline]
    fn contains(self, point: Point) -> bool {
        // A negative coordinate becomes a large unsigned one, so each axis needs one comparison.
        (point.x as usize) < self.width && (point.y as usize) < self.height
    }

    #[inline]
    fn position(self, point: Point) -> usize {
        point.y as usize * self.stride() + point.x as usize
    }

    #[inline]
    fn point(self, position: usize) -> Point {
        let stride = self.stride();
        Point::new((position % stride) as i32, (position / stride) as i32)
    }

    #[inline]
    fn delta(self, direction: Point) -> isize {
        direction.y as isize * self.stride() as isize + direction.x as isize
    }
}

#[derive(Clone, Copy)]
pub struct Cells<S> {
    cells: S,
    shape: Shape,
    offset: usize,
}

pub type GridView<'a> = Cells<&'a [u8]>;

pub type Grid<T = u8> = Cells<Vec<T>>;

impl<'a> GridView<'a> {
    pub(crate) fn from_bytes(bytes: &'a [u8]) -> Self {
        let width = offsets(bytes, b'\n').next().unwrap_or(bytes.len());
        let stride = width + 1;

        // Handle a last row with or without a line break.
        let height = if bytes.is_empty() {
            0
        } else {
            (bytes.len() + 1) / stride
        };

        debug_assert!(
            bytes.len() == height * stride || bytes.len() + 1 == height * stride,
            "Grid rows differ in length"
        );
        Cells {
            cells: bytes,
            shape: Shape { width, height },
            offset: 0,
        }
    }

    pub(crate) fn to_grid(self, border: u8) -> Grid {
        let mut grid = Grid::new(self.width(), self.height(), border);
        for (y, row) in self.rows().enumerate() {
            let start = grid.offset + y * grid.stride();
            grid.cells[start..start + row.len()].copy_from_slice(row);
        }
        grid
    }
}

impl<T: Clone> Grid<T> {
    #[inline]
    pub fn new(width: usize, height: usize, fill: T) -> Self {
        let shape = Shape { width, height };
        let stride = shape.stride();
        Cells {
            cells: vec![fill; (height + 2) * stride + 1],
            shape,
            offset: stride + 1,
        }
    }
}

impl<T, S: Deref<Target = [T]>> Cells<S> {
    #[inline]
    pub fn width(&self) -> usize {
        self.shape.width
    }

    #[inline]
    pub fn height(&self) -> usize {
        self.shape.height
    }

    #[inline]
    pub fn stride(&self) -> usize {
        self.shape.stride()
    }

    #[inline]
    pub fn position(&self, point: Point) -> usize {
        debug_assert!(self.shape.contains(point), "Point is outside the grid");
        self.shape.position(point)
    }

    #[inline]
    pub fn point(&self, position: usize) -> Point {
        self.shape.point(position)
    }

    #[inline]
    pub fn contains(&self, point: Point) -> bool {
        self.shape.contains(point)
    }

    #[inline]
    pub fn get(&self, point: Point) -> Option<&T> {
        self.contains(point)
            .then(|| &self[self.shape.position(point)])
    }

    #[inline]
    pub fn rows<'a>(&'a self) -> impl Iterator<Item = &'a [T]>
    where
        T: 'a,
    {
        (0..self.shape.height).map(|y| {
            let start = self.offset + y * self.stride();
            &self.cells[start..start + self.shape.width]
        })
    }

    #[inline]
    pub fn all_positions(&self) -> impl Iterator<Item = usize> + use<T, S> {
        self.all_positions_from(0)
    }

    #[inline]
    pub fn all_positions_from(&self, start: usize) -> impl Iterator<Item = usize> + use<T, S> {
        let Shape { width, height } = self.shape;
        let stride = self.stride();
        (start / stride..height).flat_map(move |y| (y * stride).max(start)..y * stride + width)
    }

    #[inline]
    pub fn adjacent(&self) -> [isize; 8] {
        Point::ADJACENT.map(|direction| self.shape.delta(direction))
    }

    #[inline]
    pub fn delta(&self, direction: Point) -> isize {
        self.shape.delta(direction)
    }

    #[inline]
    pub fn neighbour(&self, position: usize, direction: Direction) -> usize {
        position.wrapping_add_signed(self.delta(direction.point()))
    }

    #[inline]
    pub fn neighbours(&self, position: usize) -> [usize; 4] {
        Direction::ALL.map(|direction| self.neighbour(position, direction))
    }
}

impl<S: Deref<Target = [u8]>> Cells<S> {
    #[inline]
    pub fn find(&self, byte: u8) -> Option<usize> {
        self.positions(byte).next()
    }

    #[inline]
    pub fn positions(&self, byte: u8) -> impl Iterator<Item = usize> {
        let stride = self.stride();
        self.rows()
            .enumerate()
            .flat_map(move |(y, row)| offsets(row, byte).map(move |x| y * stride + x))
    }
}

impl<T, S: Deref<Target = [T]>> Index<Point> for Cells<S> {
    type Output = T;

    #[inline]
    fn index(&self, point: Point) -> &T {
        assert!(self.shape.contains(point), "Point is outside the grid");
        &self[self.shape.position(point)]
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    #[inline]
    fn index_mut(&mut self, point: Point) -> &mut T {
        assert!(self.shape.contains(point), "Point is outside the grid");
        let position = self.shape.position(point);
        &mut self[position]
    }
}

impl<T, S: Deref<Target = [T]>> Index<usize> for Cells<S> {
    type Output = T;

    #[inline]
    fn index(&self, position: usize) -> &T {
        &self.cells[position.wrapping_add(self.offset)]
    }
}

impl<T> IndexMut<usize> for Grid<T> {
    #[inline]
    fn index_mut(&mut self, position: usize) -> &mut T {
        &mut self.cells[position.wrapping_add(self.offset)]
    }
}

struct Offsets<'a> {
    input: &'a [u8],
    byte: u8,
    block: usize,
    rest: usize,
    found: Mask,
}

#[inline]
fn offsets(input: &[u8], byte: u8) -> Offsets<'_> {
    Offsets {
        input,
        byte,
        block: 0,
        rest: 0,
        found: 0,
    }
}

impl Iterator for Offsets<'_> {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        let input = self.input;
        loop {
            if self.found != 0 {
                let offset = self.block + self.found.trailing_zeros() as usize;
                self.found &= self.found - 1;
                return Some(offset);
            }
            if self.rest + BLOCK > input.len() {
                while self.rest < input.len() {
                    self.rest += 1;
                    if input[self.rest - 1] == self.byte {
                        return Some(self.rest - 1);
                    }
                }
                return None;
            }
            let block = &input[self.rest..self.rest + BLOCK];
            self.found = u8x64::from_slice(block).match_mask(self.byte);
            self.block = self.rest;
            self.rest += BLOCK;
        }
    }
}
