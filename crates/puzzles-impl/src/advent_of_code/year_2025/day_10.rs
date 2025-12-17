//! Day 10.
//! Incorrect answers:
//! - 125989 (too high)
//! - 17001 (no clue)
//! - 63541 (no clue)

#![allow(unused)]

use std::{
    arch::x86_64::_SIDD_LEAST_SIGNIFICANT,
    hash::{Hash, Hasher},
};

use super::*;

const FEWEST_MAX: u32 = u32::MAX;

pub struct Sol;

impl PuzzleSolution for Sol {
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
            // if i > 0 {
            //     break;
            // }
            // Sort buttons by largest first.
            b.buttons
                .sort_by(|a, b| b.effects.0.len().cmp(&a.effects.0.len()));

            // Find the fewest.
            log::info!("Iter {i}/{}", num_boxes);
            let fewest = b.fewest_joltage_bifurcation()?;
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

    fn fewest_joltage_bifurcation(&mut self) -> Result<u32> {
        log::debug!("Working {self:?}");
        let worst = self.joltage_req.reqs.iter().fold(0u32, |tot, n| tot + n);
        let mut best = worst;
        let mut state = self.joltage_req.clone();
        state.empty();
        let mut exact_cache = HashMap::new();
        let fewest = self.fewest_joltage_greedy_bifurcated(&mut state, &mut exact_cache)?;
        if fewest == worst {
            log::error!("Best is worst: {worst}");
        }
        Ok(fewest)
    }

    fn fewest_joltage_greedy(&mut self) -> Result<u32> {
        log::debug!("Working {self:?}");
        let worst = self.joltage_req.reqs.iter().fold(0u32, |tot, n| tot + n);
        let mut best = worst;
        let mut state = self.joltage_req.clone();
        state.empty();
        let mut exact_cache = HashMap::new();
        // let mut best_cache = HashMap::new();
        self.fewest_joltage_greedy_rec5(
            &mut state,
            0,
            &mut best,
            &mut exact_cache,
            // &mut best_cache,
        )?;
        if best == worst {
            log::error!("Best is worst: {worst}");
        }
        Ok(best)
    }

    fn fewest_joltage_greedy_rec_bad(
        &mut self,
        state: &mut JoltageRequirement,
        presses: u32,
        best: &mut u32,
        cache: &mut HashMap<u32, u32>,
    ) -> Result<u32> {
        // If we have an answer cached, return.
        if let Some(value) = cache.get(&presses) {
            if *value < *best {
                return Ok(*value);
            }
            // if *value < FEWEST_MAX {
            //     return Ok(*value);
            // }
        }

        // Base-case: we've hit the target.
        if *state == self.joltage_req {
            *best = (*best).min(presses);
            return Ok(presses);
        }

        // Try each button.
        // Buttons are storted by most valuable to least.
        let mut least_presses = FEWEST_MAX;
        for i in 0..self.buttons.len() {
            if self.buttons.len() == 0 {
                return Ok(FEWEST_MAX);
            }

            // Pop button, so we don't retry it recursively.
            let button = self.buttons.remove(0);

            // Find out how many times we can press.
            let mut max_pressable = self.joltage_req.max_pressable(state, &button);

            // If we can't press, skip.
            if max_pressable == 0 {
                // self.buttons.insert(i, button);
                continue;
            }

            // If we can't beat the best score, skip.
            if presses + max_pressable >= *best {
                // self.buttons.insert(i, button);
                continue;
            }

            // // First check max.
            // // If max works, we can short-cut.
            // let current_best = *best;
            // state.press_n(&button, max_pressable);
            // let fewest_after =
            //     self.fewest_joltage_greedy_rec(state, presses + max_pressable, best, cache)?;
            // state.unpress_n(&button, max_pressable);
            // if fewest_after <= *best {
            //     least_presses = fewest_after;
            //     *best = fewest_after;
            //     self.buttons.insert(i, button);
            //     break;
            // }

            // We can do a binary search to find the max_pressable. If at any time,
            // this doesn't beat best, we quit.

            let mut l = 1u32;
            let mut r = max_pressable;
            while l <= r {
                let m = l + ((r - l) / 2); // TODO: Floor?
                state.press_n(&button, m);
                let fewest_after =
                    self.fewest_joltage_greedy_rec_bad(state, presses + m, best, cache)?;
                if fewest_after < FEWEST_MAX {
                    let previous_fewest = *cache.get(&(presses + m)).unwrap_or(&FEWEST_MAX);
                    cache.insert(presses + m, previous_fewest.min(fewest_after));
                }
                state.unpress_n(&button, m);

                // If it worked, move up.
                if fewest_after <= least_presses {
                    least_presses = fewest_after;
                    l = m + 1;
                } else {
                    r = m - 1;
                }
            }
            // self.buttons.insert(i, button);
        }

        Ok(least_presses)
    }

    fn fewest_joltage_greedy_rec(
        &mut self,
        state: &mut JoltageRequirement,
        presses: u32,
        best: &mut u32,
        // Cache of buttons remaining + presses to best case.
        exact_cache: &mut HashMap<u64, u32>,
        // The best solution for a given number of presses so far.
        best_cache: &mut HashMap<u32, u32>,
    ) -> Result<u32> {
        // Base-case: we've hit the target.
        if *state == self.joltage_req {
            *best = (*best).min(presses);
            return Ok(presses);
        }

        // No buttons left: we've failed.
        if self.buttons.len() == 0 {
            // return Ok(*best);
            return Ok(FEWEST_MAX);
        }

        // If we can't beat the best cache: we've failed.
        if let Some(best) = best_cache.get(&presses) {
            if *best <= presses + 1 {
                // return Ok(FEWEST_MAX);
                return Ok(*best);
            }
        }

        // If in cache, use that value.
        let mut hasher = std::hash::DefaultHasher::new();
        // (self.buttons.len(), presses, &state).hash(&mut hasher);
        // (presses, &state).hash(&mut hasher);
        (&state, presses).hash(&mut hasher);
        // (self.buttons.len(), &state).hash(&mut hasher);
        let hash = hasher.finish();
        if let Some(computed) = exact_cache.get(&hash) {
            return Ok(*computed);
        }

        // Pop button. We won't retry it recursively.
        let button = self.buttons.remove(0);
        log::debug!("Trying {button:?}");

        // Find out how many times we can press.
        let mut max_pressable = self.joltage_req.max_pressable(state, &button);

        // We can do a binary search to find the best number of times to press it.
        let mut l = 0u32;
        let mut r = max_pressable;
        let mut least_presses = FEWEST_MAX;
        log::debug!("Least: {:?} (l {l}, r {r})", least_presses);
        while l <= r {
            let m = l + ((r - l) / 2); // TODO: Floor?

            // Check r and l, move towards the best solution.
            state.press_n(&button, l);
            let fewest_l =
                self.fewest_joltage_greedy_rec(state, presses + l, best, exact_cache, best_cache)?;
            state.unpress_n(&button, l);
            state.press_n(&button, r);
            let fewest_r =
                self.fewest_joltage_greedy_rec(state, presses + r, best, exact_cache, best_cache)?;
            state.unpress_n(&button, r);

            // Update least_presses.
            least_presses = least_presses.min(fewest_l).min(fewest_r);

            // If we've tried everything, give up.
            if r == l + 1 || r == l {
                break;
            }

            // Move towards best solution.
            log::debug!("l={l} r={r} m={m}");
            if fewest_r < fewest_l {
                l = m;
            } else if fewest_r == fewest_l {
                l = l + 1;
                r = r - 1;
            } else {
                r = m;
            }
        }

        // Add button back to support recursion.
        self.buttons.insert(0, button);

        // Update caches.
        exact_cache.insert(hash, least_presses);
        let best_so_far = match best_cache.get(&presses) {
            Some(best) => *best,
            None => FEWEST_MAX,
        };
        best_cache.insert(presses, best_so_far.min(least_presses));

        Ok(least_presses)
    }

    fn fewest_joltage_greedy_rec2(
        &mut self,
        state: &mut JoltageRequirement,
        presses: u32,
        best: &mut u32,
        // Cache for (button id + state) to best number of presses so.
        exact_cache: &mut HashMap<u64, u32>,
        // exact_cache: &mut HashMap<(u32, u32), u32>,
    ) -> Result<u32> {
        // Base-case: we've hit the target.
        if *state == self.joltage_req {
            *best = (*best).min(presses);
            return Ok(presses);
        }

        // No buttons left: we've failed.
        if self.buttons.len() == 0 {
            return Ok(FEWEST_MAX);
        }

        let button_id = self.buttons.len() as u32;
        let mut hasher = std::hash::DefaultHasher::new();
        (&state, button_id).hash(&mut hasher);
        let hash_id = hasher.finish();

        if let Some(count) = exact_cache.get(&hash_id) {
            return Ok(*count);
        }

        // Pop button. We won't retry it recursively.
        let button = self.buttons.remove(0);
        log::debug!("Trying {button:?}");

        // Find out how many times we can press.
        let mut max_pressable = self.joltage_req.max_pressable(state, &button);

        let mut least_presses = FEWEST_MAX;
        let mut least_count = 0u32;

        // // If we can't beat the cache, exit early.
        // state.press_n(&button, max_pressable);
        // let max_remaining = self.joltage_req.max_remaining_presses(state);
        // state.unpress_n(&button, max_pressable);
        // if let Some(prev_best) = exact_cache.get(&button_id) {
        //     if *prev_best <= presses + max_pressable + max_remaining {
        //         // self.buttons.insert(0, button);
        //         // return Ok(*prev_best);
        //         // return Ok(FEWEST_MAX);
        //         // least_presses = *prev_best;
        //     }
        // }

        // Try pressing button as many times as we can, starting at 0.
        // If a solution ever fails, we don't need to try pressing it than many
        // times again.
        // for n in 0..(max_pressable + 1) {
        for n in (0..(max_pressable + 1)).rev() {
            state.press_n(&button, n);
            let hash_id = (button_id, n);
            let new_fewest =
                self.fewest_joltage_greedy_rec2(state, presses + n, best, exact_cache)?;
            state.unpress_n(&button, n);

            // If we had a solution, but now we don't, quit.
            if least_presses < FEWEST_MAX && new_fewest >= least_presses {
                break;
            }

            // Update least_presses.
            least_presses = new_fewest;
        }

        // Add button back to support recursion.
        self.buttons.insert(0, button);

        // Update cache.
        exact_cache.insert(hash_id, least_presses);

        Ok(least_presses)
    }

    fn fewest_joltage_greedy_rec3(
        &self,
        state: &mut JoltageRequirement,
        presses: u32,
        best: &mut u32,
        // Caches state to how many presses to finalize the state.
        exact_cache: &mut HashMap<u64, u32>,
    ) -> Result<u32> {
        let mut hasher = std::hash::DefaultHasher::new();
        (&state,).hash(&mut hasher);
        let hash_id = hasher.finish();

        // If we have a result, return it.
        if let Some(remaining_presses) = exact_cache.get(&hash_id) {
            *best = (*best).min(presses + *remaining_presses);
            return Ok(*remaining_presses);
        }

        // Base-case: we've hit the target.
        if self.joltage_req.matches(state) {
            exact_cache.insert(hash_id, 0);
            *best = (*best).min(presses);
            return Ok(0);
        }

        // If we've gone too far, we can't solve.
        if self.joltage_req.is_surpassed_by(state) {
            exact_cache.insert(hash_id, FEWEST_MAX);
            return Ok(FEWEST_MAX);
        }

        // TODO - bonus heuristic?
        if presses >= *best {
            return Ok(FEWEST_MAX);
        }

        let mut least_remaining_presses = FEWEST_MAX;
        let mut presses_for_least = FEWEST_MAX;
        let mut best_button_count: Option<usize> = None;

        // Try pressing button as many times as we can, starting at 0.
        // If a solution ever fails, we don't need to try pressing it than many
        // times again.
        for n in (1..10).rev() {
            for button in self.buttons.iter() {
                // Stop if we're going down in button count.
                if let Some(button_count) = best_button_count {
                    if button_count > button.num_slots() {
                        break;
                    }
                }

                // Attempt.
                state.press_n(button, n);
                let new_fewest =
                    self.fewest_joltage_greedy_rec3(state, presses + n, best, exact_cache)?;
                state.unpress_n(button, n);

                if new_fewest != FEWEST_MAX {
                    // Update least_presses.
                    if new_fewest <= least_remaining_presses {
                        least_remaining_presses = least_remaining_presses.min(new_fewest);
                        presses_for_least = presses_for_least.min(n);
                    }
                    best_button_count = Some(button.num_slots());
                }

                // TODO - stop if we have a solution and num presses goes down?
            }

            if least_remaining_presses != FEWEST_MAX {
                break;
            }
        }

        // Update cache.
        exact_cache.insert(
            hash_id,
            least_remaining_presses.saturating_add(presses_for_least),
        );

        Ok(least_remaining_presses + presses_for_least)
    }

    fn fewest_joltage_greedy_rec4(
        &mut self,
        state: &mut JoltageRequirement,
        presses: u32,
        best: &mut u32,
        // Cache for (button id + state) to best number of presses so.
        exact_cache: &mut HashMap<u64, u32>,
        // exact_cache: &mut HashMap<(u32, u32), u32>,
    ) -> Result<u32> {
        // Base-case: we've hit the target.
        if *state == self.joltage_req {
            *best = (*best).min(presses);
            return Ok(presses);
        }

        // No buttons left: we've failed.
        if self.buttons.len() == 0 {
            return Ok(FEWEST_MAX);
        }

        if presses >= *best {
            return Ok(FEWEST_MAX);
        }

        // let button_id = self.buttons.len() as u32;
        // let mut hasher = std::hash::DefaultHasher::new();
        // (&state, button_id).hash(&mut hasher);
        // let hash_id = hasher.finish();

        // if let Some(count) = exact_cache.get(&hash_id) {
        //     return Ok(*count);
        // }

        let mut least_presses = FEWEST_MAX;
        let mut least_count = 0u32;

        // Pop button. We won't retry it recursively.
        let button = self.buttons.remove(0);
        // log::info!("Trying {button:?}");

        let mut possible_presses = HashSet::new();
        possible_presses.insert(0);
        possible_presses.insert(self.joltage_req.max_pressable(state, &button));
        for i in 0..self.buttons.len() {
            let mp = self.joltage_req.max_pressable(state, &self.buttons[i]);
            possible_presses.insert(mp);
        }

        let ppc = possible_presses.clone();
        for pp in ppc.iter() {
            for pp2 in ppc.iter() {
                possible_presses.insert(pp.abs_diff(*pp2));
            }
        }

        for s in state.reqs.iter() {
            for s2 in state.reqs.iter() {
                possible_presses.insert(s.abs_diff(*s2));
            }
        }

        for max_pressable in possible_presses.iter() {
            let n = *max_pressable;

            state.press_n(&button, n);
            let new_fewest =
                self.fewest_joltage_greedy_rec4(state, presses + n, best, exact_cache)?;
            state.unpress_n(&button, n);

            // Update least_presses.
            least_presses = new_fewest.min(least_presses);
        }

        // Add button back to support recursion.
        self.buttons.insert(0, button);

        // Update cache.
        // exact_cache.insert(hash_id, least_presses);

        Ok(least_presses)
    }

    fn fewest_joltage_greedy_rec5(
        &mut self,
        state: &mut JoltageRequirement,
        presses: u32,
        best: &mut u32,
        // Cache for (button id + state) to best number of presses so.
        exact_cache: &mut HashMap<u64, u32>,
        // exact_cache: &mut HashMap<(u32, u32), u32>,
    ) -> Result<u32> {
        // Base-case: we've hit the target.
        if *state == self.joltage_req {
            *best = (*best).min(presses);
            return Ok(presses);
        }

        if presses >= *best {
            return Ok(FEWEST_MAX);
        }

        // If not possible, stop.
        if !self.joltage_req.still_possible_for_other(state) {
            return Ok(FEWEST_MAX);
        }

        let mut hasher = std::hash::DefaultHasher::new();
        (&state,).hash(&mut hasher);
        let hash_id = hasher.finish();

        // Check cache.
        if let Some(cached) = exact_cache.get(&hash_id) {
            return Ok(presses + *cached);
        }

        let max_idx = self.joltage_req.max_idx_remaining(state);
        let mut buttons = Vec::new();
        for button in self.buttons.iter() {
            if button.affects_slot(max_idx) {
                buttons.push(button.clone());
            }
        }
        buttons.sort_by(|a, b| b.num_slots().cmp(&a.num_slots()));

        let mut fewest = FEWEST_MAX;
        let mut fewest_presses = 0usize;
        for button in buttons.iter() {
            let n = 1;
            state.press_n(&button, n);
            let new_fewest =
                self.fewest_joltage_greedy_rec5(state, presses + n, best, exact_cache)?;
            state.unpress_n(&button, n);

            fewest = fewest.min(new_fewest);
            fewest_presses = fewest_presses.max(button.num_slots());
            if fewest != FEWEST_MAX {
                if button.num_slots() < fewest_presses {
                    break;
                }
            }
        }

        if fewest < presses {
            bail!("WTF: {fewest} {presses}");
        }

        if fewest != FEWEST_MAX {
            exact_cache.insert(hash_id, fewest - presses);
        } else {
            exact_cache.insert(hash_id, FEWEST_MAX);
        }
        Ok(fewest)
    }

    fn fewest_joltage_greedy_bifurcated(
        &self,
        state: &mut JoltageRequirement,
        // Cache for (state) to best number of presses so.
        exact_cache: &mut HashMap<u64, u32>,
    ) -> Result<u32> {
        // Base-case: we've hit the target.
        if *state == self.joltage_req {
            return Ok(0);
        }

        // If not possible, stop.
        if !self.joltage_req.still_possible_for_other(state) {
            return Ok(FEWEST_MAX);
        }

        let mut hasher = std::hash::DefaultHasher::new();
        (&state,).hash(&mut hasher);
        let hash_id = hasher.finish();

        // Check cache.
        if let Some(cached) = exact_cache.get(&hash_id) {
            return Ok(*cached);
        }

        // Bifurcate: If all even, 2 times the lower solution.
        if state.all_even(&self.joltage_req) {
            let mut state = state.clone();
            state.halve(&self.joltage_req);
            let fewest = self.fewest_joltage_greedy_bifurcated(&mut state, exact_cache)?;
            exact_cache.insert(hash_id, fewest.saturating_add(2));
            // state.double(&self.joltage_req);
            return Ok(fewest.saturating_mul(2));
        }

        let mut fewest = FEWEST_MAX;
        for button in self.buttons.iter() {
            let n = 1;
            state.press_n(&button, n);
            let new_fewest = self.fewest_joltage_greedy_bifurcated(state, exact_cache)?;
            state.unpress_n(&button, n);

            fewest = fewest.min(new_fewest);
        }

        exact_cache.insert(hash_id, fewest.saturating_add(1));
        Ok(fewest.saturating_add(1))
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

impl Button {
    fn num_slots(&self) -> usize {
        self.effects.0.iter().fold(0usize, |tot, n| match *n {
            true => 1,
            false => 0,
        })
    }

    fn affects_slot(&self, idx: usize) -> bool {
        if idx >= self.effects.0.len() {
            return false;
        }
        self.effects.0[idx]
    }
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

#[derive(Debug, Clone, Eq, PartialEq, Default, Hash)]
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

    fn max_remaining_presses(&self, state: &mut JoltageRequirement) -> u32 {
        let mut max: u32 = 0;
        for (a, b) in self.reqs.iter().zip(state.reqs.iter()) {
            max += (*a).abs_diff(*b);
        }
        max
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

    fn is_surpassed_by(&self, state: &Self) -> bool {
        for (a, b) in self.reqs.iter().zip(state.reqs.iter()) {
            if b > a {
                return true;
            }
        }
        false
    }

    fn max_idx_remaining(&self, state: &Self) -> usize {
        let mut max = (0usize, 0u32);
        for (i, x) in self.reqs.iter().enumerate() {
            if (*x).abs_diff(state.reqs[i]) > max.1 {
                max = (i, *x);
            }
        }
        max.0
    }

    fn all_even(&self, reqs: &Self) -> bool {
        for (state, req) in self.reqs.iter().zip(reqs.reqs.iter()) {
            let diff = *req - *state;
            if diff % 2 == 1 {
                return false;
            }
        }
        true
    }

    fn halve(&mut self, reqs: &Self) {
        for (state, req) in self.reqs.iter_mut().zip(reqs.reqs.iter()) {
            let diff = *req - *state;
            *state += diff / 2;
        }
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

// impl Hash for JoltageRequirement {
//     fn hash<H: Hasher>(&self, state: &mut H) {
//         for (i, r) in self.reqs.iter().enumerate() {
//             state.write_u64((i + 1) as u64);
//             state.write_u32(r * 79245u32);
//         }
//     }
// }
