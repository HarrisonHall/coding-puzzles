//! Day 1.

#![allow(unused)]

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut zero_dial = ZeroDial::new(50);

        for line in input.split("\n") {
            match Turn::try_from(line) {
                Ok(turn) => {
                    zero_dial.turn(turn);
                }
                Err(e) => log::error!("Failed: {e}"),
            }
        }

        log::info!("Zero dial: {}", zero_dial.zeros);

        Ok(())
    }

    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut click_dial = ClickDial::new(50);

        for line in input.split("\n") {
            match Turn::try_from(line) {
                Ok(turn) => {
                    click_dial.turn(turn);
                }
                Err(e) => log::error!("Failed: {e}"),
            }
        }

        log::info!("Click dial: {}", click_dial.zeros);

        Ok(())
    }
}

#[derive(Clone, Debug)]
struct ZeroDial {
    dial: u8,
    zeros: u32,
}

impl ZeroDial {
    fn new(start: u8) -> Self {
        Self {
            dial: start,
            zeros: 0,
        }
    }

    fn turn(&mut self, t: Turn) {
        let prev = self.clone();
        self.dial = ((self.dial as i32) + (t.0 as i32)).rem_euclid(100) as u8;
        if self.dial == 0 {
            self.zeros += 1;
        }
        log::debug!("{prev:?} -> {t:?} -> {self:?}");
    }
}

impl Default for ZeroDial {
    fn default() -> Self {
        Self { dial: 0, zeros: 0 }
    }
}

#[derive(Clone, Debug)]
struct ClickDial {
    dial: u8,
    zeros: u32,
}

impl ClickDial {
    fn new(start: u8) -> Self {
        Self {
            dial: start,
            zeros: 0,
        }
    }

    fn turn(&mut self, t: Turn) {
        let mut unwrapped_t = t.clone();
        let wraps = unwrapped_t.remove_wraps();
        let prev = self.clone();
        self.dial = ((self.dial as i32) + (unwrapped_t.0 as i32)).rem_euclid(100) as u8;
        if t.0 > 0 && self.dial <= prev.dial {
            self.zeros += 1;
        } else if t.0 < 0 && self.dial == 0 {
            self.zeros += 1;
        } else if t.0 < 0 && prev.dial != 0 && self.dial >= prev.dial {
            self.zeros += 1;
        }
        // That's a bug! It's when you hit zero, not when you pass it!
        // else if t.0 < 0 && self.dial >= prev.dial {
        //     self.zeros += 1;
        // }
        self.zeros += wraps;
        log::debug!("{prev:?} -> {t:?} -> {self:?}");
    }
}

impl Default for ClickDial {
    fn default() -> Self {
        Self { dial: 0, zeros: 0 }
    }
}

#[derive(Copy, Clone, Debug)]
struct Turn(i32);

impl Turn {
    fn remove_wraps(&mut self) -> u32 {
        let total = self.0.abs();
        let wraps = total.div_euclid(100) as u32;

        self.0 = self.0.signum() * self.0.abs().rem_euclid(100);

        wraps
    }
}

impl TryFrom<&str> for Turn {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.len() <= 1 {
            bail!("Value `{value}` is not long enough.");
        }

        let dir = match &value[0..1] {
            "L" => -1,
            "R" => 1,
            _ => {
                bail!("Invalid dir: {}", &value[0..1]);
            }
        };

        let by = match value[1..].parse::<u32>() {
            Ok(by) => by,
            Err(_) => {
                bail!("Invalid parsing of {}.", &value[1..]);
            }
        } as i32;

        // log::debug!("Turn {} to {}", value, by * dir);
        Ok(Turn(by * dir))
    }
}
