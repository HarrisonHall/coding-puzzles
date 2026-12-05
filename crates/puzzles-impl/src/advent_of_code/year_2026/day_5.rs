//! Day 4.

#![allow(unused)]

use std::collections::BTreeSet;

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut total: usize = 0;

        for (i, instruction) in input.split("\n").enumerate() {
            if instruction.trim().len() == 0 {
                continue;
            }

            log::info!("HERE");
            let button_set = ButtonSet::from_str(instruction)?;
            log::info!("ButtonSet {i} {button_set:?}");
            log::info!("Combinations: {}", button_set.total_combinations());
            log::info!("Sum: {}", button_set.sum_combinations());
        }

        Ok(())
    }

    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut total: usize = 0;

        for (i, instruction) in input.split("\n").enumerate() {
            if instruction.trim().len() == 0 {
                continue;
            }

            let button_set = ButtonSet::from_str(instruction)?;
            log::info!("ButtonSet {i} {button_set:?}");
            log::info!("Sum: {}", button_set.sum_all_combinations_unlimited());
        }

        Ok(())
    }
}

#[derive(Default, Debug, Clone)]
struct ButtonSet(BTreeSet<Instruction>);

impl ButtonSet {
    fn from_str(instructions: &str) -> Result<Self> {
        let mut total = BTreeSet::new();

        for ins in instructions.split(" ") {
            total.insert(Instruction::from_str(ins)?);
        }

        Ok(Self(total))
    }

    fn total_combinations(&self) -> usize {
        let mut all_values: HashSet<usize> = HashSet::new();

        let mut button_set = self.clone();

        Self::combinations_inner(0, &mut all_values, &mut button_set, Microwave::new());

        log::debug!("All combs: {:?}", all_values);

        all_values.len()
    }

    fn sum_combinations(&self) -> usize {
        let mut all_values: HashSet<usize> = HashSet::new();

        let mut button_set = self.clone();

        Self::combinations_inner(0, &mut all_values, &mut button_set, Microwave::new());

        all_values.iter().fold(0, |acc, b| acc + *b)
    }

    fn combinations_inner(
        depth: usize,
        all_values: &mut HashSet<usize>,
        button_set: &ButtonSet,
        microwave: Microwave,
    ) {
        if depth >= 3 {
            return;
        }

        let all_buttons = button_set.clone();
        for button in button_set.0.iter() {
            let mut m = microwave.clone();
            m.operate(*button);
            all_values.insert(m.value);
            Self::combinations_inner(depth + 1, all_values, button_set, m.clone());
        }
    }

    fn sum_all_combinations_unlimited(&self) -> usize {
        let mut all_values: HashSet<usize> = HashSet::new();

        let mut button_set = self.clone();

        Self::combinations_inner_unlimited(0, &mut all_values, &mut button_set, Microwave::new());

        all_values.iter().fold(0, |acc, b| acc + *b)
    }

    fn combinations_inner_unlimited(
        depth: usize,
        all_values: &mut HashSet<usize>,
        button_set: &ButtonSet,
        microwave: Microwave,
    ) {
        for button in button_set.0.iter() {
            let mut m = microwave.clone();
            m.operate_limited(*button);
            if all_values.contains(&m.value) {
                continue;
            }
            all_values.insert(m.value);
            Self::combinations_inner_unlimited(depth + 1, all_values, button_set, m.clone());
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Instruction {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    SwapAToB(u8, u8),
    Octal,
    Backspace,
}

impl Instruction {
    fn from_str(value: &str) -> Result<Self> {
        if value.len() <= 2 {
            bail!("Value not long enough: {value}");
        }
        let inner = &value[1..value.len() - 1];
        let first = inner.chars().nth(0).unwrap();

        Ok(match first {
            '*' => {
                let number: u8 = inner.chars().nth(1).unwrap() as u8 - 0x30;
                Self::Multiply(number)
            }
            '/' => {
                let number: u8 = inner.chars().nth(1).unwrap() as u8 - 0x30;
                Self::Divide(number)
            }
            'o' => Self::Octal,
            'b' => Self::Backspace,
            _ => {
                if inner.len() == 1 {
                    let number: u8 = first as u8 - 0x30;
                    Self::Append(number)
                } else {
                    let number: u8 = first as u8 - 0x30;
                    let last = inner.chars().nth(3).unwrap() as u8 - 0x30;
                    Self::SwapAToB(number, last)
                }
            }
        })
    }
}

#[derive(Clone, Debug)]
struct Microwave {
    value: usize,
    display: String,
}

impl Microwave {
    fn new() -> Self {
        Self {
            value: 0,
            display: "0".to_string(),
        }
    }

    fn operate(&mut self, op: Instruction) -> Result<()> {
        match op {
            Instruction::Append(n) => {
                if self.value == 0 {
                    self.value = n as usize;
                    self.display = format!("{}", self.value);
                } else {
                    self.display = format!("{}{}", self.display, n);
                    self.value = self.display.parse()?;
                }
            }
            Instruction::Multiply(n) => {
                self.value *= n as usize;
                self.display = format!("{}", self.value);
            }
            Instruction::Divide(n) => {
                self.value /= n as usize;
                self.display = format!("{}", self.value);
            }
            Instruction::SwapAToB(a, b) => {
                self.display = self.display.replace(&a.to_string(), &b.to_string());
                self.value = self.display.parse()?;
            }
            Instruction::Octal => {
                self.display = format!("{:o}", self.value);
                self.value = self.display.parse()?;
            }
            Instruction::Backspace => {
                if self.display.len() <= 1 {
                    self.value = 0;
                    self.display = "0".to_string();
                } else {
                    self.display.pop();
                    self.value = self.display.parse()?;
                }
            }
        };

        Ok(())
    }

    fn operate_limited(&mut self, op: Instruction) -> Result<()> {
        let original = self.clone();

        match op {
            Instruction::Append(n) => {
                if self.value == 0 {
                    self.value = n as usize;
                    self.display = format!("{}", self.value);
                } else {
                    self.display = format!("{}{}", self.display, n);
                    self.value = self.display.parse()?;
                }
            }
            Instruction::Multiply(n) => {
                self.value *= n as usize;
                self.display = format!("{}", self.value);
            }
            Instruction::Divide(n) => {
                self.value /= n as usize;
                self.display = format!("{}", self.value);
            }
            Instruction::SwapAToB(a, b) => {
                self.display = self.display.replace(&a.to_string(), &b.to_string());
                self.value = self.display.parse()?;
            }
            Instruction::Octal => {
                self.display = format!("{:o}", self.value);
                self.value = self.display.parse()?;
            }
            Instruction::Backspace => {
                if self.display.len() <= 1 {
                    self.value = 0;
                    self.display = "0".to_string();
                } else {
                    self.display.pop();
                    self.value = self.display.parse()?;
                }
            }
        };

        if self.display.len() > 4 {
            *self = original;
        }

        Ok(())
    }
}
