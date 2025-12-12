//! Day 10.
//! Incorrect answers:
//! - 125989 (too high)
//! - 17001 (no clue)

#![allow(unused)]

use super::*;

const FEWEST_MAX: u32 = 999;

pub struct Sol;

impl Solution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut b = Boxes::try_from(input)?;
        log::info!("Fewest: {}", b.total_fewest()?);
        Ok(())
    }

    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut b = Boxes::try_from(input)?;
        log::info!("Fewest: {}", b.total_fewest_joltage()?);
        Ok(())
    }
}

#[derive(Clone, Debug)]
struct Boxes {
    boxes: Vec<Box>,
}

impl Boxes {
    fn total_fewest(&self) -> Result<u32> {
        let mut total = 0u32;
        for (i, b) in self.boxes.iter().enumerate() {
            log::info!("Iter {i}/{}", self.boxes.len());
            let fewest = b.fewest_naive()?;
            log::info!("  {}", fewest);
            total += fewest;
        }
        Ok(total)
    }

    fn total_fewest_joltage_naive(&self) -> Result<u32> {
        let mut total = 0u32;
        for (i, b) in self.boxes.iter().enumerate() {
            log::info!("Iter {i}/{}", self.boxes.len());
            let fewest = b.fewest_joltage_naive()?;
            log::info!("  {}", fewest);
            total += fewest;
        }
        Ok(total)
    }

    fn total_fewest_joltage(&mut self) -> Result<u32> {
        let mut total = 0u32;
        let num_boxes = self.boxes.len();
        for (i, b) in self.boxes.iter_mut().enumerate() {
            // Sort buttons by largest first.
            b.buttons
                .sort_by(|a, b| b.effects.0.len().cmp(&a.effects.0.len()));
            log::info!("Iter {i}/{}", num_boxes);
            let fewest = b.fewest_joltage_greedy()?;
            log::info!("  {}", fewest);
            total += fewest;
        }
        log::info!("As float: {}", total);
        Ok(total)
    }
}

impl Default for Boxes {
    fn default() -> Self {
        Self { boxes: Vec::new() }
    }
}

impl TryFrom<&str> for Boxes {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut boxes = Self::default();

        for line in value.split("\n") {
            if line.len() == 0 {
                continue;
            }

            boxes.boxes.push(Box::try_from(line)?);
        }

        Ok(boxes)
    }
}

#[derive(Debug, Clone, Hash, Eq, PartialEq, Default)]
struct Box {
    goal: Goal,
    buttons: Vec<Button>,
    joltage_req: JoltageRequirement,
}

impl Box {
    fn fewest_naive(&self) -> Result<u32> {
        // let mut fewest = 999u32;
        let mut fewest = 9u32;

        let mut state = self.goal.into_slots();
        fewest = fewest.min(self.fewest_naive_rec(&mut state, 0, fewest)?);

        Ok(fewest)
    }

    fn fewest_naive_rec(&self, state: &mut Slots, presses: u32, max: u32) -> Result<u32> {
        if presses > max {
            return Ok(max);
        }
        let mut fewest = max;
        for (i, button) in self.buttons.iter().enumerate() {
            state.toggle_button(button)?;
            if self.goal.matches(state) {
                fewest = fewest.min(presses + 1);
            } else {
                fewest = fewest.min(self.fewest_naive_rec(state, presses + 1, fewest)?);
            }
            state.toggle_button(button)?;
        }
        Ok(fewest)
    }

    fn fewest_joltage_naive(&self) -> Result<u32> {
        let mut fewest = 999u32;

        let mut state = self.joltage_req.clone();
        state.empty();
        fewest = fewest.min(self.fewest_joltage_naive_rec(&mut state, 0, fewest)?);

        Ok(fewest)
    }

    fn fewest_joltage_naive_rec(
        &self,
        state: &mut JoltageRequirement,
        presses: u32,
        max: u32,
    ) -> Result<u32> {
        if presses >= max {
            return Ok(max);
        }
        if !self.joltage_req.still_possible_for_other(state) {
            return Ok(max);
        }
        let mut fewest = max;
        for (i, button) in self.buttons.iter().enumerate() {
            state.press(button)?;
            if self.joltage_req.matches(state) {
                fewest = fewest.min(presses + 1);
            } else {
                fewest = fewest.min(self.fewest_joltage_naive_rec(state, presses + 1, fewest)?);
            }
            state.unpress(button)?;
        }
        Ok(fewest)
    }

    fn fewest_joltage_solved(&self) -> Result<f32> {
        bail!("Library not found!");
        // let count = self.goal.slots.0.len().max(self.buttons.len());

        // use ndarray::prelude::*;
        // use ndarray_linalg::Solve;

        // // let mut a = Array2::<f32>::zeros((count, count));
        // // let mut a = Array2::<f32>::zeros((count + 1, count));
        // let mut a = Array2::<f32>::zeros((count, count + 1));
        // for (i, b) in self.buttons.iter().enumerate() {
        //     for (j, on) in b.effects.0.iter().enumerate() {
        //         if *on {
        //             a[[j, i]] = 1.0;
        //         }
        //     }
        // }

        // // let mut b = Array1::<f32>::zeros(count);
        // for (i, c) in self.joltage_req.reqs.iter().enumerate() {
        //     // b[i] = *c as f32;
        //     // a[[count, i]] = *c as f32;
        //     a[[i, count]] = *c as f32;
        // }

        // use ndarray_linalg::norm::Norm;

        // log::info!("A: {a}");
        // let x = a.norm_l1();
        // log::info!("norm-l1: {x}");
        // log::info!("norm-l2: {}", a.norm_l2());
        // log::info!("norm-max: {}", a.norm_max());
        // return Ok(x);

        // // // Ax=b
        // // match a.least_squares(&b) {
        // //     // match a.solve_into(b.clone()) {
        // //     // match a.solve(&b.clone()) {
        // //     Ok(x) => {
        // //         log::info!("Solved: {:?}", &x);
        // //         log::error!("A: {:?}", &a);
        // //         log::error!("b: {:?}", &b);
        // //         Ok(x.solution.iter().fold(0u32, |tot, v| tot + *v as u32))
        // //     }
        // //     Err(e) => {
        // //         // log::error!("A: {:?}", &a);
        // //         // log::error!("b: {:?}", &b);
        // //         // bail!("Failed to solve");
        // //         Ok(1)
        // //     }
        // // }

        // // use nalgebra::{self as na, OMatrix, OVector, U2};

        // // let mut a = OMatrix::<f32, na::Dyn, na::Dyn>::zeros(count, count);
        // // // let mut a = OMatrix::<i32, na::Dyn, na::Dyn>::zeros(count, count);
        // // for (i, b) in self.buttons.iter().enumerate() {
        // //     for (j, on) in b.effects.0.iter().enumerate() {
        // //         if *on {
        // //             a[(j, i)] = 1.0;
        // //             // a[(i, j)] = 1.0;
        // //             // a[(j, i)] = 1;
        // //             // a[j][i] = 1.0;
        // //             // a[[j, i]] = 1.0;
        // //         }
        // //     }
        // // }

        // // let mut b = OVector::<f32, na::Dyn>::zeros(count);
        // // // let mut b = OVector::<i32, na::Dyn>::zeros(count);
        // // for (i, c) in self.joltage_req.reqs.iter().enumerate() {
        // //     b[i] = *c as f32;
        // //     // b[i] = *c as i32;
        // // }

        // // // let epsilon = 1e-14;
        // // let epsilon = 1e-4;
        // // let results = lstsq::lstsq(&a, &b, epsilon).unwrap();
        // // // let results = lstsq::lstsq(&a, &b, 1).unwrap();

        // // log::debug!("RES: {:?}", results.solution);

        // // let tot = results.solution.iter().fold(0f32, |tot, n| tot + n);
        // // log::debug!("RES: {:?}", tot);

        // // Ok(tot)
    }

    fn fewest_joltage_greedy(&self) -> Result<u32> {
        // let mut best = FEWEST_MAX;
        let worst = self.joltage_req.reqs.iter().fold(0u32, |tot, n| tot + n);
        let mut best = worst;
        let mut state = self.joltage_req.clone();
        state.empty();
        self.fewest_joltage_greedy_rec(&mut state, 0, &mut best)?;
        if best == worst {
            log::error!("Best is worst: {worst}");
        }
        Ok(best)
    }

    fn fewest_joltage_greedy_rec(
        &self,
        state: &mut JoltageRequirement,
        presses: u32,
        best: &mut u32,
    ) -> Result<u32> {
        // Base-case: we've hit the target.
        if *state == self.joltage_req {
            // if self.joltage_req.satisfies_fuzzy(state) {
            *best = (*best).min(presses);
            return Ok(presses);
        }

        for button in &self.buttons {
            let mut max_pressable = self.joltage_req.max_pressable(state, button);
            // let mut max_pressable = self.joltage_req.max_pressable_fuzzy(state, button);
            if max_pressable == 0 {
                continue;
            }

            if presses + max_pressable > *best {
                continue;
            }

            max_pressable = 1;
            // if max_pressable > 50 {
            //     max_pressable = 50;
            //     // // } else if max_pressable > 25 {
            //     // //     max_pressable = 25;
            //     // } else if max_pressable > 10 {
            //     //     max_pressable = 10;
            //     // } else {
            //     //     max_pressable = 1;
            // }

            state.press_n(button, max_pressable);
            let fewest_after =
                self.fewest_joltage_greedy_rec(state, presses + max_pressable, best)?;
            state.unpress_n(button, max_pressable);
        }
        Ok(*best)
    }
}

impl TryFrom<&str> for Box {
    type Error = anyhow::Error;
    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut b = Self::default();
        for input in value.split(" ") {
            if input.starts_with("[") {
                b.goal = Goal::try_from(input)?;
                continue;
            }
            if input.starts_with("(") {
                b.buttons.push(Button::try_from(input)?);
                continue;
            }
            if input.starts_with("{") {
                b.joltage_req = JoltageRequirement::try_from(input)?;
                continue;
            }
            bail!("Invalid input: {input}");
        }
        Ok(b)
    }
}

#[derive(Debug, Clone, Hash, Eq, PartialEq, Default)]
struct Slots(Vec<bool>);

impl Slots {
    fn set(&mut self, slot: bool, pos: Option<usize>) {
        if let Some(pos) = pos {
            while self.0.len() <= pos {
                self.0.push(false);
            }
            self.0[pos] = slot;
        } else {
            self.0.push(slot);
        }
    }

    fn toggle_button(&mut self, button: &Button) -> Result<()> {
        for (i, press) in button.effects.0.iter().enumerate() {
            if *press {
                self.toggle(i);
            }
        }
        Ok(())
    }

    fn toggle(&mut self, slot: usize) -> Result<()> {
        if slot < self.0.len() {
            self.0[slot] = !self.0[slot];
            return Ok(());
        }
        bail!("Invalid slot: {slot} {:?}", &self.0);
    }

    fn matches(&self, other: &Slots) -> bool {
        if self.0.len() != other.0.len() {
            return false;
        }
        for (a, b) in self.0.iter().zip(other.0.iter()) {
            if a != b {
                return false;
            }
        }
        true
    }
}

#[derive(Debug, Clone, Hash, Eq, PartialEq, Default)]
struct Goal {
    slots: Slots,
}

impl Goal {
    fn into_slots(&self) -> Slots {
        let mut s = self.slots.clone();
        for s in s.0.iter_mut() {
            *s = false;
        }
        s
    }

    fn matches(&self, slots: &Slots) -> bool {
        self.slots.matches(slots)
    }
}

impl TryFrom<&str> for Goal {
    type Error = anyhow::Error;
    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut s = Self::default();
        for c in value.chars() {
            match c {
                '[' => continue,
                ']' => continue,
                '.' => s.slots.set(false, None),
                '#' => s.slots.set(true, None),
                _ => bail!("Invalid goal char: '{c}'"),
            }
        }
        Ok(s)
    }
}

#[derive(Debug, Clone, Hash, Eq, PartialEq, Default)]
struct Button {
    effects: Slots,
}

impl TryFrom<&str> for Button {
    type Error = anyhow::Error;
    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut s = Self::default();
        for n in value[1..value.len() - 1].split(",") {
            match n.parse::<usize>() {
                Ok(d) => {
                    s.effects.set(true, Some(d));
                }
                Err(e) => bail!("Failed to parse button: {e}"),
            }
        }
        Ok(s)
    }
}

#[derive(Debug, Clone, Hash, Eq, PartialEq, Default)]
struct JoltageRequirement {
    reqs: Vec<u32>,
}

impl JoltageRequirement {
    fn empty(&mut self) {
        for v in self.reqs.iter_mut() {
            *v = 0;
        }
    }

    fn matches(&self, other: &JoltageRequirement) -> bool {
        if self.reqs.len() != other.reqs.len() {
            return false;
        }
        for (a, b) in self.reqs.iter().zip(other.reqs.iter()) {
            if a != b {
                return false;
            }
        }
        true
    }

    fn still_possible_for_other(&self, other: &JoltageRequirement) -> bool {
        if self.reqs.len() != other.reqs.len() {
            return false;
        }
        for (v1, v2) in self.reqs.iter().zip(other.reqs.iter()) {
            if *v2 > *v1 {
                return false;
            }
        }
        true
    }

    fn press(&mut self, button: &Button) -> Result<()> {
        self.press_n(button, 1)
    }

    fn press_n(&mut self, button: &Button, n: u32) -> Result<()> {
        if button.effects.0.len() > self.reqs.len() {
            bail!("Invalid button for req! {:?} {:?}", self, button);
        }
        for (i, press) in button.effects.0.iter().enumerate() {
            if *press {
                self.reqs[i] += n;
            }
        }
        Ok(())
    }

    fn unpress(&mut self, button: &Button) -> Result<()> {
        self.unpress_n(button, 1)
    }

    fn unpress_n(&mut self, button: &Button, n: u32) -> Result<()> {
        if button.effects.0.len() > self.reqs.len() {
            bail!("Invalid button for req! {:?} {:?}", self, button);
        }
        for (i, press) in button.effects.0.iter().enumerate() {
            if *press {
                if self.reqs[i] < n {
                    bail!("Can't unpress when zero!");
                }
                self.reqs[i] -= n;
            }
        }
        Ok(())
    }

    fn max_pressable(&self, state: &mut JoltageRequirement, button: &Button) -> u32 {
        let mut max: Option<u32> = None;
        for (i, b) in button.effects.0.iter().enumerate() {
            if !*b {
                continue;
            }

            if state.reqs[i] >= self.reqs[i] {
                return 0;
            }

            if max.is_none() {
                max = Some(self.reqs[i] - state.reqs[i]);
            } else {
                max = Some((self.reqs[i] - state.reqs[i]).min(max.unwrap()));
            }
        }
        max.unwrap_or(0)
    }

    fn max_pressable_fuzzy(&self, state: &mut JoltageRequirement, button: &Button) -> u32 {
        let mut max: Option<u32> = None;
        for (i, b) in button.effects.0.iter().enumerate() {
            if !*b {
                continue;
            }

            if state.reqs[i] >= self.reqs[i] {
                continue;
            }

            if max.is_none() {
                max = Some(self.reqs[i] - state.reqs[i]);
            } else {
                // or min?
                // max = Some((self.reqs[i] - state.reqs[i]).max(max.unwrap()));
                max = Some((self.reqs[i] - state.reqs[i]).min(max.unwrap()));
            }
        }
        max.unwrap_or(0)
    }

    fn matches_exact(&self, other: &Self) -> bool {
        *self == *other
    }

    fn satisfies_fuzzy(&self, state: &Self) -> bool {
        for (a, b) in self.reqs.iter().zip(state.reqs.iter()) {
            if b < a {
                return false;
            }
        }
        true
    }
}

impl TryFrom<&str> for JoltageRequirement {
    type Error = anyhow::Error;
    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut s = Self::default();
        for n in value[1..value.len() - 1].split(",") {
            match n.parse::<u32>() {
                Ok(d) => {
                    s.reqs.push(d);
                }
                Err(e) => bail!("Failed to parse button: {e}"),
            }
        }
        Ok(s)
    }
}
