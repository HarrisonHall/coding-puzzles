//! Day 6.

#![allow(unused)]

use super::*;

pub fn day_6() -> Result<()> {
    let input = Inputs::read_input(6, "input")?;

    let mut c = Calculations::try_from(input.as_str())?;

    println!("Count: {}", c.total());

    let cc = CephCalculations::try_from(input.as_str())?;
    // println!("CC: {:?}", cc);
    println!("Rot: {}", cc.total());

    Ok(())
}

#[derive(Clone, Debug)]
struct Calculation {
    values: Vec<u64>,
    // originals: Vec<String>,
    operation: Operation,
}

impl Calculation {
    fn calculate(&self) -> u64 {
        // println!("Calc: {:?}", self);
        self.operation.operate(&self.values)
    }

    // fn rotate(&mut self) {
    //     println!("Calc: {:?}", self);

    //     let mut new_nums: Vec<String> = self.values.iter().map(|_| String::new()).collect();
    //     for (i, num) in self.values.iter().enumerate() {
    //         let string = format!("{num}");
    //         for (j, d) in string.chars().enumerate() {
    //             new_nums[j].push(d);
    //         }
    //     }
    //     for (i, new_num) in new_nums.iter().enumerate() {
    //         match new_num.parse::<u64>() {
    //             Ok(d) => self.values[i] = d,
    //             Err(_) => panic!("Could not parse {new_num} as num!"),
    //         }
    //     }

    //     println!("Rotted: {:?}", self);
    // }
}

impl Default for Calculation {
    fn default() -> Self {
        Self {
            values: Vec::new(),
            // originals: Vec::new(),
            operation: Operation::Add,
        }
    }
}

#[derive(Clone, Debug)]
struct Calculations {
    calculations: Vec<Calculation>,
}

impl Calculations {
    fn total(&self) -> u64 {
        self.calculations
            .iter()
            .fold(0, |tot, c| tot + c.calculate())
    }

    // fn rotate(&mut self) {
    //     for c in &mut self.calculations {
    //         c.rotate();
    //     }
    // }
}

impl TryFrom<&str> for Calculations {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut calcs = Self {
            calculations: Vec::new(),
        };

        for (i, line) in value.split("\n").enumerate() {
            let mut j = 0usize;
            for val in line.split(" ") {
                if val.len() == 0 {
                    continue;
                }

                if calcs.calculations.len() <= j {
                    calcs.calculations.push(Calculation::default());
                }

                match val.parse::<u64>() {
                    Ok(d) => calcs.calculations[j].values.push(d),
                    Err(_) => match Operation::try_from(val) {
                        Ok(op) => calcs.calculations[j].operation = op,
                        Err(_) => bail!("Value `{val}` is neither num nor op."),
                    },
                }

                j += 1;
            }
        }

        Ok(calcs)
    }
}

struct CephCalculations {
    calculations: Calculations,
}

impl CephCalculations {
    fn total(&self) -> u64 {
        self.calculations.total()
    }
}

impl TryFrom<&str> for CephCalculations {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut calcs = Calculations {
            calculations: Vec::new(),
        };

        let num_lines = value
            .split("\n")
            .fold(0usize, |tot, l| tot + (if l.len() > 0 { 1 } else { 0 }));
        let mut num_cols = 0usize;

        // Map of col, row (x, y) to char
        let mut table = HashMap::<(usize, usize), char>::new();
        for (y, line) in value.split("\n").enumerate() {
            num_cols = num_cols.max(line.len());
            for (x, c) in line.chars().enumerate() {
                table.insert((x, y), c);
            }
        }

        let mut calc_count: usize = 0;
        let mut s = String::new();
        calcs.calculations.push(Calculation::default());
        for x in 0..num_cols {
            s.clear();
            for y in 0..num_lines {
                let c = table.get(&(x, y)).unwrap_or_else(|| &' ');
                if *c == ' ' {
                    continue;
                }
                if c.is_digit(10) {
                    s.push(*c);
                    continue;
                }
                if let Ok(op) = Operation::try_from(c.to_string().as_str()) {
                    calcs.calculations[calc_count].operation = op;
                }
            }

            if s.len() == 0 {
                calc_count += 1;
                calcs.calculations.push(Calculation::default());
                continue;
            }

            if let Ok(val) = s.parse::<u64>() {
                calcs.calculations[calc_count].values.push(val);
            } else {
                bail!("Not a number: `{s}`");
            }
        }

        // println!("Calcs: {:?}", calcs);

        Ok(Self {
            calculations: calcs,
        })
    }
}

#[derive(Debug, Copy, Clone)]
enum Operation {
    Multiply,
    Add,
}

impl Operation {
    fn operate(&self, values: &[u64]) -> u64 {
        match *self {
            Self::Multiply => values.iter().fold(1, |tot, v| tot * v),
            Self::Add => values.iter().fold(0, |tot, v| tot + v),
        }
    }
}

impl TryFrom<&str> for Operation {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        match value {
            "*" => Ok(Self::Multiply),
            "+" => Ok(Self::Add),
            _ => bail!("Invalid operation: `{value}`"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input() -> Result<()> {
        let input = Inputs::read_input(6, "test_input")?;

        let mut c = Calculations::try_from(input.as_str())?;

        println!("Count: {}", c.total());

        let cc = CephCalculations::try_from(input.as_str())?;
        // println!("CC: {:?}", cc);
        println!("Rot: {}", cc.total());

        Ok(())
    }
}
