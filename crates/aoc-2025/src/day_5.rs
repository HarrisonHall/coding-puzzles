//! Day 5.
//! Wrong answers pt 2:
//! - 355739580603752
//! - 355739580603752

#![allow(unused)]

use super::*;

pub fn day_5() -> Result<()> {
    let input = Inputs::read_input(5, "input")?;

    let mut w = IngredientList::try_from(input.as_str())?;

    println!("Count: {}", w.count());
    println!("Valids: {}", w.total_fresh_possible());
    Ok(())
}

#[derive(Clone, Debug)]
struct IngredientList {
    valid_ranges: Vec<ValidRange>,
    ingredients: Vec<u64>,
}

impl IngredientList {
    fn count(&self) -> u64 {
        let mut c = 0;

        for ingredient in &self.ingredients {
            if self.is_fresh(*ingredient) {
                // println!("Fresh: {ingredient}");
                c += 1;
            }
        }

        c
    }

    fn total_fresh_possible(&self) -> u64 {
        let mut set = RangeSet::new();

        for range in &self.valid_ranges {
            // println!("Inserting: {range:?}");
            set.add(range.clone());
            // println!("Set: {set:?}\n");
            // let mut line = String::new();
            // let b1 = std::io::stdin().read_line(&mut line).unwrap();
        }

        return set.total();
    }

    fn total_fresh_possible_naive(&self) -> u64 {
        let mut set = HashSet::new();

        for range in &self.valid_ranges {
            println!("Range: {range:?}");
            for i in range.lower..range.higher + 1 {
                set.insert(i);
            }
        }

        return set.len() as u64;
    }

    fn is_fresh(&self, ingredient: u64) -> bool {
        for range in &self.valid_ranges {
            if range.contains(ingredient) {
                return true;
            }
        }
        false
    }
}

impl TryFrom<&str> for IngredientList {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut invalid_ranges = Vec::new();
        let mut ingredients = Vec::new();

        let lines = value.split("\n");
        let mut parsing_ids: bool = false;
        for line in lines {
            if line.len() == 0 {
                parsing_ids = true;
                continue;
            }

            if parsing_ids {
                match line.parse::<u64>() {
                    Ok(d) => ingredients.push(d),
                    Err(_) => bail!("Ingredient {line} is not id."),
                }
            } else {
                invalid_ranges.push(ValidRange::try_from(line)?);
            }
        }

        Ok(Self {
            valid_ranges: invalid_ranges,
            ingredients,
        })
    }
}

#[derive(Debug, Copy, Clone)]
struct ValidRange {
    lower: u64,
    higher: u64,
}

impl ValidRange {
    fn contains(&self, val: u64) -> bool {
        return val >= self.lower && val <= self.higher;
    }
}

impl TryFrom<&str> for ValidRange {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let splits: Vec<u64> = value
            .split("-")
            .map(|v| match v.parse::<u64>() {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("InvalidRange not a number {v}");
                    0
                }
            })
            .collect();
        if splits.len() != 2 {
            bail!("Invalid split: {splits:?}");
        }

        Ok(Self {
            lower: splits[0],
            higher: splits[1],
        })
    }
}

#[derive(Debug)]
struct RangeSet {
    ranges: Vec<ValidRange>,
}

impl RangeSet {
    fn new() -> Self {
        Self { ranges: Vec::new() }
    }

    fn add(&mut self, range: ValidRange) {
        // Find lower matching range.
        let mut lower_match: Option<usize> = None;
        for (i, other) in self.ranges.iter().enumerate() {
            if other.contains(range.lower) {
                lower_match = Some(i);
                break;
            }
        }

        // Find higher matching range.
        let mut higher_match: Option<usize> = None;
        for (i, other) in self.ranges.iter().enumerate() {
            if other.contains(range.higher) {
                higher_match = Some(i);
                break;
            }
        }

        // If only one match, update range.
        if lower_match.is_some() && higher_match.is_none() {
            self.ranges[lower_match.unwrap()].higher =
                self.ranges[lower_match.unwrap()].higher.max(range.higher);
            return;
        }
        if lower_match.is_none() && higher_match.is_some() {
            self.ranges[higher_match.unwrap()].lower =
                self.ranges[higher_match.unwrap()].lower.min(range.lower);
            return;
        }

        // If both match, merge ranges.
        if lower_match.is_some() && higher_match.is_some() {
            if lower_match.unwrap() == higher_match.unwrap() {
                // Inclusive!
                return;
            }
            let lower = range.lower.min(self.ranges[lower_match.unwrap()].lower);
            let higher = range.higher.max(self.ranges[higher_match.unwrap()].higher);
            for i in 0..(higher_match.unwrap() - lower_match.unwrap() + 1) {
                println!("  - Removing {:?}", self.ranges[lower_match.unwrap()]);
                self.ranges.remove(lower_match.unwrap());
            }
            self.ranges
                .insert(lower_match.unwrap(), ValidRange { lower, higher });
            return;
        }

        // If no match, insert range.
        // But before we insert the range, we need to remove all ranges that this
        // encapsulates.
        {
            let mut i = 0usize;
            while i < self.ranges.len() {
                if range.contains(self.ranges[i].lower) && range.contains(self.ranges[i].higher) {
                    println!("  - Removing {:?}", self.ranges[i]);
                    self.ranges.remove(i);
                    continue;
                }
                i += 1;
            }
        }

        let mut insert_pos: usize = 0;
        for (i, other) in self.ranges.iter().enumerate() {
            insert_pos = i;
            if range.lower < other.lower {
                break;
            }
        }
        self.ranges.insert(insert_pos, range);
    }

    fn total(&self) -> u64 {
        let mut c = 0;
        for range in &self.ranges {
            c += range.higher - range.lower + 1;
        }
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
    // fn test_input() -> Result<()> {
    //     let input = Inputs::read_input(5, "test_input")?;

    //     let mut w = IngredientList::try_from(input.as_str())?;

    //     println!("Count: {}", w.count());
    //     println!("Valids: {}", w.total_fresh_possible());
    //     Ok(())
    // }
}
