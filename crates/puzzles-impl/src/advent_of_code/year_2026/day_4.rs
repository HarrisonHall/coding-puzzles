//! Day 4.

#![allow(unused)]

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut total: usize = 0;

        for (i, instruction) in input.split("\n").enumerate() {
            if instruction.trim().len() == 0 {
                continue;
            }

            let code = Code::from_str(instruction)?;
            let shortest = code.shortest()?;
            log::debug!("Code {i} shortest={shortest}");
            total += shortest;
        }

        log::info!("Total: {}", total);

        Ok(())
    }

    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut total: usize = 0;

        let input = input.replace("\n", "");

        for (i, instruction) in input.split("\n").enumerate() {
            if instruction.trim().len() == 0 {
                continue;
            }

            let code = Code::from_str(instruction)?;
            let shortest = code.shortest()?;
            log::debug!("Code {i} shortest={shortest}");
            total += shortest;
        }

        log::info!("Total: {}", total);

        Ok(())
    }
}

#[derive(Default, Debug)]
struct Code(Vec<Instruction>);

impl Code {
    pub fn from_str(instructions: &str) -> Result<Self> {
        let mut total = Vec::new();

        for c in instructions.chars() {
            total.push(Instruction::from_char(c)?);
        }

        Ok(Self(total))
    }

    // pub fn matches(a: &[Instruction], b: &[Instruction]) -> Result<bool> {
    //     if a.len() != b.len() {
    //         return Ok(false);
    //     }

    //     Ok(a.iter().zip(b.iter()).all(|(a, b)| *a == *b))
    // }

    pub fn matches_narrowing(a: &mut [Instruction], b: &[Instruction]) -> Result<bool> {
        log::debug!("a {a:?} b {b:?}");
        for i in 0..a.len() {
            if i >= b.len() {
                return Ok(true);
            }
            if a[i] == b[i] {
                continue;
            }
            if b[i] == Instruction::Unknown {
                continue;
            }
            if a[i] == Instruction::Unknown {
                a[i] = b[i];
                continue;
            }

            return Ok(false);
        }

        Ok(true)
    }

    pub fn slice(&self, start: usize, len: usize) -> Result<Self> {
        let vals = &self.0[start..(start + len).min(self.0.len())];
        // if vals.len() != len {
        //     bail!("Invalid len");
        // }

        Ok(Self(vals.iter().map(|v| *v).collect()))
    }

    pub fn shortest(&self) -> Result<usize> {
        let mut len = 0;
        'main_loop: while len <= self.0.len() {
            len += 1;

            let mut offset = 0;
            let mut start = Self(vec![Instruction::Unknown; len]);

            while offset < self.0.len() {
                if !Self::matches_narrowing(&mut start.0, &self.slice(offset, len)?.0)? {
                    continue 'main_loop;
                }

                offset += len;
            }

            return Ok(len);
        }

        Ok(self.0.len())
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Instruction {
    Unknown,
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Instruction {
    fn from_char(value: char) -> Result<Self> {
        match value {
            'r' => Ok(Self::R),
            'o' => Ok(Self::O),
            'y' => Ok(Self::Y),
            'g' => Ok(Self::G),
            'b' => Ok(Self::B),
            'v' => Ok(Self::V),
            '?' => Ok(Self::Unknown),
            _ => bail!("Invalid value: '{value:?}'"),
        }
    }
}
