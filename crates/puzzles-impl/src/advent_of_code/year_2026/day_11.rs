//! Day 10.

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let instructions = Instructions::from_str(input)?;
        let id = instructions.accumulate(2026)?;
        log::info!("Accumulated: 2026 -> {}", id);
        Ok(())
    }

    fn solution_part2(&self, _input: &str) -> anyhow::Result<()> {
        Ok(())
    }
}

#[derive(Debug, Default, Clone)]
struct Instructions {
    instructions: Vec<Instruction>,
}

impl Instructions {
    fn from_str(input: &str) -> Result<Self> {
        let mut instructions = Vec::new();

        for line in input.split("\n") {
            if line.trim().len() == 0 {
                continue;
            }
            instructions.push(match Instruction::from_str(line.trim()) {
                Ok(i) => i,
                Err(e) => bail!("Could not process instruction '{line}': {e}"),
            });
        }

        Ok(Self { instructions })
    }

    fn accumulate(&self, start: i64) -> Result<i64> {
        let mut total = start;
        for instruction in &self.instructions {
            total = instruction.run(total);
        }

        Ok(total)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
enum Instruction {
    Add(i64, Condition),
    Sub(i64, Condition),
}

impl Instruction {
    fn from_str(input: &str) -> Result<Self> {
        let add_re_cond = Regex::new(r"acc = acc \+ (.*) if acc (.*) (.*)").unwrap();
        let sub_re_cond = Regex::new(r"acc = (.*) - acc if acc (.*) (.*)").unwrap();
        let add_re = Regex::new(r"acc = acc \+ (.*)").unwrap();
        let sub_re = Regex::new(r"acc = (.*) - acc").unwrap();

        if let Some(caps) = add_re_cond.captures(input) {
            return Ok(Self::Add(
                caps[1].parse()?,
                Condition::from_str(&caps[2], &caps[3])?,
            ));
        }
        if let Some(caps) = sub_re_cond.captures(input) {
            return Ok(Self::Sub(
                caps[1].parse()?,
                Condition::from_str(&caps[2], &caps[3])?,
            ));
        }
        if let Some(caps) = add_re.captures(input) {
            return Ok(Self::Add(caps[1].parse()?, Condition::None));
        }
        if let Some(caps) = sub_re.captures(input) {
            return Ok(Self::Sub(caps[1].parse()?, Condition::None));
        }

        bail!("Invalid input: '{input}'")
    }

    fn run(&self, input: i64) -> i64 {
        match self {
            Self::Add(val, cond) => {
                if cond.is_true_for(input) {
                    val + input
                } else {
                    input
                }
            }
            Self::Sub(val, cond) => {
                if cond.is_true_for(input) {
                    val - input
                } else {
                    input
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
enum Condition {
    None,
    GreaterThan(i64),
    LessThan(i64),
}

impl Condition {
    fn from_str(cond: &str, val: &str) -> Result<Self> {
        Ok(match cond {
            ">" => Self::GreaterThan(val.parse()?),
            "<" => Self::LessThan(val.parse()?),
            _ => bail!("Cannot ."),
        })
    }

    fn is_true_for(&self, val: i64) -> bool {
        match self {
            Self::None => true,
            Self::GreaterThan(other) => val > *other,
            Self::LessThan(other) => val < *other,
        }
    }
}
