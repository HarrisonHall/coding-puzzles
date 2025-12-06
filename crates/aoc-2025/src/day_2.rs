//! Day 2.
//! Not:
//! - 38158151658
//! - 38158151648

#![allow(unused)]

use super::*;

pub fn day_2() -> Result<()> {
    let input = Inputs::read_input(2, "input")?;

    let mut total = 0;
    let mut count = 0;

    for r in input.replace("\n", "").split(",") {
        println!("r '{r}'");
        let mut range = Range::try_from(r)?;
        println!("Parsed: {range:?}");

        // while let Some(next_invalid) = range.next_invalid() {
        while let Some(next_invalid) = range.next_n_invalid() {
            total += 1;
            count += next_invalid;
            println!("  Invalid: {next_invalid} total={total} count={count}");
        }
    }

    println!("Count={count}");
    Ok(())
}

#[derive(Clone, Debug)]
struct Range {
    left: u64,
    right: u64,
    next: NumBuf,
}

impl Range {
    fn next_invalid(&mut self) -> Option<u64> {
        if self.next.num() > self.right {
            return None;
        }

        self.next.increment_to_dup();
        // println!("  ++ {self:?}");
        if self.next.num() <= self.right {
            return Some(self.next.num());
        }

        None
    }

    fn next_n_invalid(&mut self) -> Option<u64> {
        if self.next.num() > self.right {
            return None;
        }

        self.next.increment_to_n_dup();
        // println!("  ++ {self:?}");
        if self.next.num() <= self.right {
            return Some(self.next.num());
        }

        None
    }
}

impl TryFrom<&str> for Range {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut r = Range::default();
        let mut left: Option<u64> = None;
        let mut right: Option<u64> = None;

        for num in value.split("-") {
            if left.is_none() {
                left = match num.parse::<u64>() {
                    Ok(p) => Some(p),
                    Err(e) => bail!("!Left {e}"),
                };
                continue;
            }
            if right.is_none() {
                right = match num.parse::<u64>() {
                    Ok(p) => Some(p),
                    Err(e) => bail!("!Right {e}"),
                };
                continue;
            }

            bail!("Invalid remainder: '{num}'");
        }

        if left.is_none() || right.is_none() {
            bail!("Failed to parse Range: '{value}'");
        }

        Ok(Self {
            left: left.unwrap(),
            right: right.unwrap(),
            next: NumBuf::from_num(left.unwrap().saturating_sub(1))?,
        })
    }
}

impl Default for Range {
    fn default() -> Self {
        Self {
            left: 0,
            right: 0,
            next: NumBuf::from_num(0).unwrap(),
        }
    }
}

#[derive(Debug, Clone)]
struct NumBuf {
    num: u64,
    buf: Vec<u8>,
}

impl NumBuf {
    fn from_num(num: u64) -> Result<Self> {
        let mut buf = Vec::<u8>::new();
        let s = format!("{num}");
        for c in s.chars() {
            buf.push(match c.to_digit(10) {
                Some(d) => d as u8,
                None => bail!("`{c}` is not digit!"),
            });
        }

        Ok(Self { num, buf })
    }

    fn num(&self) -> u64 {
        self.num
    }

    fn compute_num(&mut self) {
        let mut num: u64 = 0;
        for (i, d) in self.buf.iter().rev().enumerate() {
            num += (*d as u64) * (10u64.pow(i as u32));
        }
        self.num = num;
    }

    fn increment_to_dup(&mut self) {
        // If buf is odd, advance to even.
        if self.buf.len() % 2 == 1 {
            // println!("  - Advance to even.");
            for c in &mut self.buf {
                *c = 0;
            }
            self.buf.insert(0, 1);
            let even_len = self.buf.len();
            self.buf[(even_len / 2)] = 1;
            self.compute_num();
            return;
        }

        // Calculate ranges.
        let left_range = 0..(self.buf.len() / 2);
        let right_range = (self.buf.len() / 2)..(self.buf.len());

        // If right half < left half, copy over.
        let mut left_greater = false;
        for (i, j) in left_range.clone().zip(right_range.clone()) {
            if self.buf[i] > self.buf[j] {
                left_greater = true;
                break;
            }
            if self.buf[j] > self.buf[i] {
                break;
            }
        }
        if left_greater {
            // println!("  - Left greater!");
            // Copy over.
            for (i, j) in left_range.zip(right_range) {
                self.buf[j] = self.buf[i];
            }
            self.compute_num();
            return;
        }

        // If left half is all 9s, append 10 and try again.
        let mut all_nines: bool = true;
        for i in left_range.clone() {
            if self.buf[i] != 9 {
                all_nines = false;
                break;
            }
        }
        if all_nines {
            // println!("  - All 9s, power-up!");
            self.buf.insert(0, 0);
            for c in &mut self.buf {
                *c = 0;
            }
            self.buf.insert(0, 1);
            let even_len = self.buf.len();
            self.buf[(even_len / 2) - 1] = 1;
            self.compute_num();
            return;
        }

        // Increment left half.
        // println!("  - Increment left!");
        for i in left_range.clone().rev() {
            if self.buf[i] == 9 {
                self.buf[i] = 0;
            } else {
                self.buf[i] += 1;
                break;
            }
        }
        // Copy over.
        for (i, j) in left_range.zip(right_range) {
            self.buf[j] = self.buf[i];
        }
        self.compute_num();
        return;
    }

    // fn increment_to_n_dup(&mut self) {
    //     let mut token_len: usize = (self.buf.len() / 2);
    //     while token_len > 0 {
    //         if self.split_by_n_and_increment(token_len) {
    //             return;
    //         }
    //         token_len -= 1;
    //     }
    //     todo!()
    // }

    // fn split_by_n_and_increment(&mut self, n: usize) -> bool {
    //     if self.buf.len().rem_euclid(n) != 0 {
    //         return false;
    //     }
    // }

    fn increment_to_n_dup(&mut self) {
        loop {
            self.increment();
            let mut chunk_size: usize = (self.buf.len() / 2);
            while chunk_size > 0 {
                if NumBuf::chunks_match(&self.buf, chunk_size) {
                    return;
                }
                chunk_size -= 1;
            }
        }
    }

    fn chunks_match(buf: &[u8], chunk_size: usize) -> bool {
        if buf.len().rem_euclid(chunk_size) != 0 {
            return false;
        }
        let num_chunks = buf.len().div_euclid(chunk_size);
        // println!("  - n equals {chunk_size} {num_chunks} {}", buf.len());
        for chunk in 0..(num_chunks - 1) {
            // println!("HERE!");
            if !NumBuf::equal_bufs(
                &buf[chunk * chunk_size..(chunk + 1) * chunk_size],
                &buf[(chunk + 1) * chunk_size..(chunk + 2) * chunk_size],
            ) {
                return false;
            }
        }
        true
    }

    fn equal_bufs(a: &[u8], b: &[u8]) -> bool {
        if a.len() != b.len() {
            return false;
        }
        for (i, j) in a.iter().zip(b.iter()) {
            if i != j {
                return false;
            }
        }
        true
    }

    fn increment(&mut self) {
        self.num += 1;
        for i in (0..self.buf.len()).rev() {
            if self.buf[i] == 9 {
                self.buf[i] = 0;
            } else {
                self.buf[i] += 1;
                return;
            }
        }
        for i in (0..self.buf.len()) {
            self.buf[i] = 0;
        }
        self.buf.insert(0, 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
    // fn test_day_2() -> Result<()> {
    //     let input = String::from(
    //         "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124",
    //         // "11-22",
    //     );

    //     let mut total = 0;
    //     let mut count = 0;

    //     for r in input.split(",") {
    //         let mut range = Range::try_from(r)?;
    //         println!("Parsed: {range:?}");

    //         // while let Some(next_invalid) = range.next_invalid() {
    //         while let Some(next_invalid) = range.next_n_invalid() {
    //             total += 1;
    //             count += next_invalid;
    //             println!("  Invalid: {next_invalid} total={total} count={count}");
    //         }
    //     }

    //     println!("Count={count}");

    //     Ok(())
    // }
}
