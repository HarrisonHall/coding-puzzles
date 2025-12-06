//! Day 1.

#![allow(unused)]

use super::*;

pub fn day_4() -> Result<()> {
    let input = Inputs::read_input(4, "input")?;

    let mut w = Warehouse::try_from(input.as_str())?;

    println!("Count: {}", w.count_and_remove_all());
    // println!("W: {:?}", w);
    Ok(())
}

#[derive(Clone, Debug)]
struct Warehouse {
    grid: HashMap<(usize, usize), char>,
    width: usize,
    height: usize,
}

impl Warehouse {
    fn count(&self) -> u64 {
        let mut c = 0;

        for i in 0..self.width {
            let i = i as i32;
            for j in 0..self.height {
                let j = j as i32;
                if !self.is_tp(i, j) {
                    continue;
                }
                if self.tp_count_around(i, j) < 4 {
                    c += 1;
                }
            }
        }

        c
    }

    fn count_and_remove(&mut self) -> u64 {
        let mut to_remove = Vec::<(usize, usize)>::new();

        for iu in 0..self.width {
            let i = iu as i32;
            for ju in 0..self.height {
                let j = ju as i32;
                if !self.is_tp(i, j) {
                    continue;
                }
                if self.tp_count_around(i, j) < 4 {
                    to_remove.push((iu, ju));
                }
            }
        }

        for roll in &to_remove {
            self.grid.remove(roll);
        }

        to_remove.len() as u64
    }

    fn count_and_remove_all(&mut self) -> u64 {
        let mut c = 0;
        loop {
            let removed = self.count_and_remove();
            if removed == 0 {
                break;
            }
            c += removed;
        }
        c
    }

    fn is_tp(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 {
            return false;
        }
        if let Some(c) = self.grid.get(&(x as usize, y as usize)) {
            return *c == '@';
        }

        false
    }

    fn tp_count_around(&self, x: i32, y: i32) -> u64 {
        let mut count = 0;

        for i in x - 1..x + 2 {
            for j in y - 1..y + 2 {
                if i == x && j == y {
                    continue;
                }
                if self.is_tp(i, j) {
                    count += 1;
                }
            }
        }

        count
    }
}

impl TryFrom<&str> for Warehouse {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut grid = HashMap::new();
        let mut width = 0;
        let mut height = 0;
        for (i, line) in value.split("\n").enumerate() {
            for (j, c) in line.chars().enumerate() {
                width = width.max(i + 1);
                height = height.max(j + 1);
                grid.insert((i, j), c);
            }
        }

        Ok(Self {
            grid,
            width,
            height,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
    // fn test_input() -> Result<()> {
    //     let input = Inputs::read_input(4, "test_input")?;

    //     let mut w = Warehouse::try_from(input.as_str())?;

    //     println!("Count: {}", w.count_and_remove_all());
    //     println!("W: {:?}", w);
    //     Ok(())
    // }
}
