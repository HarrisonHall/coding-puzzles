//! Day 8.

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut puzzle = Puzzle::from_str(input)?;
        log::info!("Puzzle: {:?}", puzzle);
        log::info!("Password: {}", puzzle.password()?);
        Ok(())
    }

    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut puzzle = Puzzle::from_str(input)?;
        puzzle.password_start += 100000000000000;
        let (password_start, flipped) = puzzle.minimum_offset_flipped()?;
        log::info!("DONE start={password_start} flipped={flipped}");
        puzzle.password_start = password_start;
        let mut password = puzzle.password()?;
        log::info!("Password: {}", password);
        password = password.chars().rev().collect();
        log::info!("Password: {}", password);
        Ok(())
    }
}

#[derive(Debug, Default, Clone)]
struct Puzzle {
    seed: String,
    password_start: usize,
    password_length: usize,
    extended_input: String,
}

impl Puzzle {
    fn from_str(input: &str) -> Result<Self> {
        let input_re =
            Regex::new(r"Seed: (.*)\nPassword start: (.*)\nPassword length: (.*)").unwrap();
        if let Some(caps) = input_re.captures(input.trim()) {
            log::debug!("Input: {}", &caps[0]);
            let seed = caps[1].to_string();
            let password_start = caps[2].parse()?;
            let password_length = caps[3].parse()?;
            let extended_input = seed.clone();
            return Ok(Self {
                seed,
                password_start,
                password_length,
                extended_input,
            });
        }

        bail!("Invalid input: '{}'", input);
    }

    fn password(&mut self) -> Result<String> {
        let password_end = self.password_start + self.password_length;

        let mut n = 1;
        while self.extended_input.len() < password_end {
            self.extend(n);
            n += 1;
        }

        Ok(self.extended_input[self.password_start - 1..password_end - 1].to_owned())
    }

    fn extend(&mut self, n: usize) {
        let extension: String = self.extended_input[n - 1..n - 1 + n]
            .chars()
            .rev()
            .collect();
        self.extended_input += &extension;
    }

    fn cycle_len(&self) -> Result<Option<usize>> {
        log::debug!("EXTLEN: {}", self.extended_input.len());
        for offset in 0..self.extended_input.len() / 2 {
            let mut len = self.seed.len();
            while offset + len < self.extended_input.len() / 2 {
                let first_half = &self.extended_input[offset..offset + len];
                let second_half = &self.extended_input[offset + len..offset + len + len];
                assert!(first_half.len() == second_half.len());
                if first_half == second_half {
                    log::info!("Found cycle at offset={} len={}", offset, len);
                    return Ok(Some(len));
                }

                len += 1;
            }
        }

        Ok(None)
    }

    fn minimum_offset_flipped(&self) -> Result<(usize, bool)> {
        let mut flipped = false;
        let mut password_start = self.password_start;
        #[allow(unused)]
        let mut depth = 1;
        loop {
            let target_len = password_start + self.password_length;

            // First find number of iterations to find pass.
            let mut iteration = 0usize;
            let mut total_len: usize = self.seed.len();
            while total_len < target_len {
                iteration += 1;
                total_len += iteration;
            }

            log::info!("Requires iteration={iteration} len={total_len}");

            // Move to previous iteration.
            let new_password_start =
                iteration + 1 + (total_len - password_start - self.password_length);
            let new_total_len = total_len - iteration;
            let new_iteration = iteration - 1;

            // assert!(new_password_start > new_iteration);

            if new_password_start >= new_iteration
                && new_password_start + self.password_length < new_total_len
            {
                flipped = !flipped;
                password_start = new_password_start;
                depth += 1;
                log::info!("iteration={iteration} len={total_len} flipped={flipped}");
                {
                    let mut p = self.clone();
                    p.password_start = password_start;
                    let mut password = p.password()?;
                    if flipped {
                        password = password.chars().rev().collect();
                    }
                    log::info!("CHECK: {password}");
                }
                log::info!("iteration={iteration} len={total_len} flipped={flipped}");
            } else {
                return Ok((password_start, flipped));
            }
        }
    }
}
