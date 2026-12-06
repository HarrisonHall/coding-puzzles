//! Day 3.

#![allow(unused)]

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut muls = Muls::try_from(input)?;
        log::info!("Total: {}", muls.total());
        Ok(())
    }
    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut muls = Muls::from_with_flags(input)?;
        log::info!("Total: {}", muls.total());
        Ok(())
    }
}

#[derive(Clone, Debug)]
struct Muls {
    muls: Vec<Mul>,
}

impl Muls {
    fn total(&self) -> u64 {
        self.muls.iter().fold(0u64, |tot, mul| tot + mul.multiply())
    }

    fn from_with_flags(value: &str) -> Result<Self> {
        let mut muls = Self::default();

        let mut doing: bool = true;
        for i in 0..value.len() {
            if let Ok(inst) = Instruction::try_from(&value[i..]) {
                match inst {
                    Instruction::Do => doing = true,
                    Instruction::Dont => doing = false,
                    Instruction::Mul(mul) => {
                        if doing {
                            muls.muls.push(mul);
                        }
                    }
                }
            }
        }

        Ok(muls)
    }
}

impl Default for Muls {
    fn default() -> Self {
        Self { muls: Vec::new() }
    }
}

impl TryFrom<&str> for Muls {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut muls = Self::default();

        for i in 0..value.len() {
            if let Ok(mul) = Mul::try_from(&value[i..]) {
                muls.muls.push(mul);
            }
        }

        Ok(muls)
    }
}

#[derive(Debug, Clone)]
struct Mul {
    a: u64,
    b: u64,
}

impl Mul {
    fn multiply(&self) -> u64 {
        self.a * self.b
    }
}

impl Default for Mul {
    fn default() -> Self {
        Self { a: 0, b: 0 }
    }
}

impl TryFrom<&str> for Mul {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        if !value.starts_with("mul(") {
            bail!("Not a multiply.");
        }

        log::debug!("Is mul: `{}`", value);

        let left_start = 4;
        let mut left_end = 4;
        for (i, c) in value.chars().enumerate() {
            if i <= left_start {
                log::debug!("Not yet! {c}");
                continue;
            }
            if c.is_digit(10) {
                log::debug!("Digit! {c}");
                left_end = i;
                continue;
            }
            if c == ',' {
                log::debug!("Comma! {c}");
                left_end = i;
                break;
            }
            log::debug!("Hmm: {}", &value[left_start..left_end]);
            bail!("Invalid character in left.");
        }
        let left = &value[left_start..left_end];

        // log::debug!("Here: `{}` ({}-{})", left, left_start, left_end);

        let right_start = left_end + 1;
        let mut right_end = right_start;
        for (i, c) in value.chars().enumerate() {
            if i <= right_start {
                log::debug!("Not yet! {c}");
                continue;
            }
            if c.is_digit(10) {
                log::debug!("Digit! {c}");
                right_end = i;
                continue;
            }
            if c == ')' {
                log::debug!("Paren! {c}");
                right_end = i;
                break;
            }
            bail!("Invalid character in right.");
        }
        let right = &value[right_start..right_end];

        log::debug!("Left {} Right {}", left, right);

        if left.len() == 0 || right.len() == 0 {
            bail!("Empty number!");
        }

        match (left.parse::<u64>(), right.parse::<u64>()) {
            (Ok(l), Ok(r)) => Ok(Mul { a: l, b: r }),
            _ => bail!("Could not parse nums Mul({},{})", left, right),
        }
    }
}

enum Instruction {
    Do,
    Dont,
    Mul(Mul),
}

impl TryFrom<&str> for Instruction {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        if value.starts_with("don't()") {
            log::info!("Dont!");
            return Ok(Self::Dont);
        }
        if value.starts_with("do()") {
            log::info!("Do!");
            return Ok(Self::Do);
        }
        if let Ok(mul) = Mul::try_from(value) {
            return Ok(Self::Mul(mul));
        }
        bail!("Not an instruction.");
    }
}
