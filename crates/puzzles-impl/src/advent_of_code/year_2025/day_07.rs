//! Day 7.

#![allow(unused)]

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut s = Setup::try_from(input)?;
        s.split_beam();
        log::info!("Splits: {}", s.splits);
        Ok(())
    }
    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut s = Setup::try_from(input)?;
        let qsplits = s.split_quantum_beam(0);
        log::info!("Quantum splits: {} ({})", qsplits, s.splits);
        Ok(())
    }
}

#[derive(Clone)]
struct Setup {
    spaces: HashMap<Point, Space>,
    width: usize,
    height: usize,
    splits: usize,
    // q-cache enabled DP so we don't have to resolve the same timeline multiple times.
    q_cache: HashMap<Point, u64>,
}

impl Setup {
    fn get_space(&self, point: &Point) -> Space {
        match self.spaces.get(point) {
            Some(s) => *s,
            None => Space::Empty,
        }
    }

    fn set_space(&mut self, point: &Point, space: Space) {
        self.spaces.insert(point.clone(), space);
    }

    fn split_beam(&mut self) {
        for uy in 0..self.height {
            for ux in 0..self.width {
                let point = Point {
                    x: ux as i32,
                    y: uy as i32,
                };
                match self.get_space(&point) {
                    Space::Empty => {
                        let up = point.add(0, -1);
                        if self.get_space(&up) == Space::Beam {
                            self.set_space(&point, Space::Beam);
                        }
                    }
                    Space::Start => {
                        let down = point.add(0, 1);
                        if self.get_space(&down) == Space::Empty {
                            self.set_space(&down, Space::Beam);
                        }
                    }
                    Space::Split => {
                        let up = point.add(0, -1);
                        let mut split = false;
                        if self.get_space(&up) == Space::Beam {
                            let right = point.add(1, 0);
                            if self.get_space(&right) == Space::Empty {
                                self.set_space(&right, Space::Beam);
                                split = true;
                            }
                            let left = point.add(-1, 0);
                            if self.get_space(&left) == Space::Empty {
                                self.set_space(&left, Space::Beam);
                                split = true;
                            }
                        }
                        if split {
                            self.splits += 1;
                        }
                    }
                    Space::Beam => {}
                }
            }
        }
    }

    fn split_quantum_beam(&mut self, uy: usize) -> u64 {
        if (uy >= self.height) {
            return 0;
        }

        let mut qsplits = 0u64;

        for ux in 0..self.width {
            if qsplits > 0 {
                return qsplits;
            }
            let point = Point {
                x: ux as i32,
                y: uy as i32,
            };
            match self.get_space(&point) {
                Space::Empty => {}
                Space::Start => {
                    // Starting case.
                    let down = point.add(0, 1);
                    if self.get_space(&down) == Space::Empty {
                        self.set_space(&down, Space::Beam);
                        qsplits += self.split_quantum_beam(uy + 1);
                        self.set_space(&down, Space::Empty);
                    }
                }
                Space::Split => {}
                Space::Beam => {
                    // Base case: we made it to the end.
                    if (uy == self.height - 1) {
                        return 1;
                    }

                    // Split the timeline.
                    let down = point.add(0, 1);
                    if let Some(cached) = self.q_cache.get(&down) {
                        return *cached;
                    }
                    match self.get_space(&down) {
                        Space::Empty => {
                            self.set_space(&down, Space::Beam);
                            let c = self.split_quantum_beam(uy + 1);
                            self.q_cache.insert(point.clone(), c);
                            qsplits += c;
                            self.set_space(&down, Space::Empty);
                        }
                        Space::Split => {
                            let mut c = 0u64;
                            let right = down.add(1, 0);
                            if self.get_space(&right) == Space::Empty {
                                self.set_space(&right, Space::Beam);
                                c += self.split_quantum_beam(uy + 1);
                                self.set_space(&right, Space::Empty);
                            }
                            let left = down.add(-1, 0);
                            if self.get_space(&left) == Space::Empty {
                                self.set_space(&left, Space::Beam);
                                c += self.split_quantum_beam(uy + 1);
                                self.set_space(&left, Space::Empty);
                            }
                            self.q_cache.insert(point.clone(), c);
                            qsplits += c;
                        }
                        _ => {
                            log::warn!("Invalid problem space {down:?}");
                        }
                    }
                }
            }
        }

        qsplits
    }
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            spaces: HashMap::new(),
            width: 0,
            height: 0,
            splits: 0,
            q_cache: HashMap::new(),
        }
    }
}

impl TryFrom<&str> for Setup {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut setup = Setup::default();

        for (y, line) in value.split("\n").enumerate() {
            if line.len() == 0 {
                continue;
            }

            setup.height += 1;
            setup.width = line.len();

            for (x, c) in line.chars().enumerate() {
                setup.spaces.insert(
                    Point {
                        x: x as i32,
                        y: y as i32,
                    },
                    Space::from(c),
                );
            }
        }

        Ok(setup)
    }
}

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn add(&self, x: i32, y: i32) -> Self {
        Self {
            x: self.x + x,
            y: self.y + y,
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Space {
    Empty,
    Start,
    Split,
    Beam,
}

impl From<char> for Space {
    fn from(value: char) -> Self {
        match value {
            'S' => Self::Start,
            '^' => Self::Split,
            '|' => Self::Beam,
            '.' => Self::Empty,
            _ => {
                log::warn!("Unexpected space: '{value}'");
                Self::Empty
            }
        }
    }
}
