//! Day 3.

#![allow(unused)]

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut map = Map::default();

        for (row, line) in input.split("\n").enumerate() {
            for (col, c) in line.chars().enumerate() {
                if let Ok(Plot::Tree) = Plot::from_char(c) {
                    map.insert_plot(row, col);
                }
            }
        }

        log::debug!("Map: {:?}", map);
        log::info!("Total: {}", map.total_squares_strict()?);

        Ok(())
    }

    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut map = Map::default();

        for (row, line) in input.split("\n").enumerate() {
            for (col, c) in line.chars().enumerate() {
                if let Ok(Plot::Tree) = Plot::from_char(c) {
                    map.insert_plot(row, col);
                }
            }
        }

        log::debug!("Map: {:?}", map);
        log::info!("Total: {}", map.total_squares_rotated()?);

        Ok(())
    }
}

#[derive(Default, Debug)]
struct Map {
    row_cols: HashMap<usize, HashSet<usize>>,
    col_rows: HashMap<usize, HashSet<usize>>,
}

impl Map {
    pub fn insert_plot(&mut self, row: usize, col: usize) {
        if let Some(cols) = self.row_cols.get_mut(&row) {
            cols.insert(col);
        } else {
            let mut map = HashSet::new();
            map.insert(col);
            self.row_cols.insert(row, map);
        }
        if let Some(rows) = self.col_rows.get_mut(&col) {
            rows.insert(row);
        } else {
            let mut map = HashSet::new();
            map.insert(row);
            self.col_rows.insert(col, map);
        }
    }

    pub fn has_plot(&self, row: usize, col: usize) -> Result<bool> {
        let rc_exists = match self.row_cols.get(&row) {
            Some(rs) => rs.contains(&col),
            None => false,
        };
        let cr_exists = match self.col_rows.get(&col) {
            Some(cs) => cs.contains(&row),
            None => false,
        };

        if cr_exists == rc_exists {
            Ok(rc_exists)
        } else {
            bail!("Invalid result {} != {}", cr_exists, rc_exists);
        }
    }

    pub fn count_squares_strict(&self, row: usize, col: usize) -> Result<usize> {
        match (self.row_cols.get(&row), self.col_rows.get(&col)) {
            (Some(cols), Some(rows)) => {
                let mut total = 0usize;
                for other_col in cols.iter().filter(|o| **o > col) {
                    for other_row in rows.iter().filter(|o| **o > row) {
                        let is_square = (other_col - col) == (other_row - row);
                        if is_square && self.has_plot(*other_row, *other_col)? {
                            total += 1;
                        }
                    }
                }
                log::debug!("Total straight from {row}x{col}={total}");
                Ok(total)
            }
            // (None, None) => Ok(0),
            (None, None) => bail!("Called on invalid value! {} {}", row, col),
            _ => bail!("Value has rows but not cols! {} {}", row, col),
        }
    }

    pub fn total_squares_strict(&self) -> Result<usize> {
        let mut total = 0usize;
        for row in self.row_cols.keys() {
            for col in self.col_rows.keys() {
                if self.has_plot(*row, *col)? {
                    total += self.count_squares_strict(*row, *col)?;
                }
            }
        }

        Ok(total)
    }

    pub fn count_squares_rotated_only(&self, row: usize, col: usize) -> Result<usize> {
        let mut total = 0usize;
        for other_row in self.row_cols.keys() {
            for other_col in self.col_rows.keys() {
                // Skip empty.
                if !self.has_plot(*other_row, *other_col)? {
                    continue;
                }

                // Ensure next piece is to the right and down.
                if *other_col <= col || *other_row <= row {
                    continue;
                }

                let row_diff = (*other_row as isize) - (row as isize);
                let col_diff = (*other_col) as isize - (col as isize);

                let p3_row = row as isize - col_diff;
                let p3_col = col as isize + row_diff;

                let p4_row = p3_row + row_diff;
                let p4_col = p3_col + col_diff;

                if p3_row < 0 || p3_col < 0 || p4_row < 0 || p4_col < 0 {
                    continue;
                }

                // if (p3_row <= row as isize && p3_col <= col as isize)
                //     || (p4_row <= row as isize && p4_col <= col as isize)
                // {
                //     continue;
                // }

                if self.has_plot(p3_row as usize, p3_col as usize)?
                    && self.has_plot(p4_row as usize, p4_col as usize)?
                {
                    total += 1;
                }
            }
        }

        log::debug!("Total rotated from {row}x{col}={total}");
        Ok(total)
    }

    pub fn total_squares_rotated(&self) -> Result<usize> {
        let mut total = 0usize;
        for row in self.row_cols.keys() {
            for col in self.col_rows.keys() {
                if self.has_plot(*row, *col)? {
                    total += self.count_squares_rotated_only(*row, *col)?
                        + self.count_squares_strict(*row, *col)?;
                }
            }
        }

        Ok(total)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Plot {
    Ground,
    Tree,
}

impl Plot {
    fn from_char(value: char) -> Result<Self> {
        match value {
            '.' => Ok(Self::Ground),
            '#' => Ok(Self::Tree),
            _ => bail!("Invalid value: '{value:?}'"),
        }
    }
}
