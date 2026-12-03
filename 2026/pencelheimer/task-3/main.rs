#![allow(unused)]

use std::{
    collections::{HashMap, HashSet},
    env::{self, args},
    error::Error,
    fs,
    iter::repeat,
};

#[derive(Eq, PartialEq, Hash, Clone, Copy, Debug)]
struct Point {
    x: usize,
    y: usize,
}

impl From<(&usize, &usize)> for Point {
    fn from(value: (&usize, &usize)) -> Self {
        Self {
            x: *value.0,
            y: *value.1,
        }
    }
}

#[derive(Default, Debug)]
struct PointAxis(HashMap<usize, HashSet<usize>>);

impl PointAxis {
    pub fn insert(&mut self, k: usize, v: usize) {
        match self.0.get_mut(&k) {
            Some(axis) => axis.insert(v),
            None => self.0.insert(k, HashSet::from([v])).is_none(),
        };
    }

    pub fn at(&self, k: usize) -> Option<&HashSet<usize>> {
        self.0.get(&k)
    }
}

#[derive(Default, Debug)]
struct PointSet {
    points: HashSet<Point>,
    by_x: PointAxis,
    by_y: PointAxis,
}

impl PointSet {
    fn insert(&mut self, point: Point) {
        self.points.insert(point);
        self.by_x.insert(point.x, point.y);
        self.by_y.insert(point.y, point.x);
    }

    fn count_squares(&self, point: Point) -> usize {
        let Some(by_x) = self.by_x.at(point.x) else { return 0; };
        let Some(by_y) = self.by_y.at(point.y) else { return 0; };

        // we have Cartesian product at home. Cartesian product at home:
        by_x.iter()
            .flat_map(|&y| repeat(y).zip(by_y))
            .filter(|&(y, &x)| y != point.y && x != point.x)
            .filter(|&(y, &x)| x.abs_diff(point.x) == y.abs_diff(point.y))
            .filter(|&(y, &x)| self.points.contains(&Point { x, y }))
            .count()
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = args().collect();
    let [_bin, input, ..] = args.as_slice() else {
        panic!("not enough args")
    };

    let mut points = PointSet::default();
    let mut squares = 0;

    for (y, line) in fs::read_to_string(input)?.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            match c {
                '.' => continue,
                '#' => points.insert(Point { x, y }),
                _ => panic!("unexpected {c:?} after {input}:{y}:{x}"),
            }

            squares += points.count_squares(Point { x, y })
        }
    }

    println!("{squares}");

    Ok(())
}
