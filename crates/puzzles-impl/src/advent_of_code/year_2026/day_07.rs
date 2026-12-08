//! Day 7.

#![allow(unused)]

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut map = Map::from_input(input)?;
        log::debug!("Num instructions: {}", map.instructions.len());
        map.reduce()?;
        log::info!("SHOVEL: {:?}", map.shovel()?);
        Ok(())
    }

    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut map = Map::from_input(input)?;
        log::debug!("Num instructions: {}", map.instructions.len());
        map.reduce()?;
        log::info!("X: {:?}", map.map.get("X"));
        log::info!("RHD: {:?}", map.map.get("RHD"));
        log::info!("QS: {:?}", map.map.get("QS"));
        log::info!("HMRNCQ: {:?}", map.map.get("HMRNCQ"));
        log::info!("?: {:?}", map.map.get("HR"));
        log::info!("?: {:?}", map.map.get("WGD"));
        log::info!("?: {:?}", map.map.get("TDWW"));
        log::info!("?: {:?}", map.map.get("JSSRBK"));
        Ok(())
    }
}

#[derive(Debug, Default, Clone)]
struct Map {
    instructions: Vec<Instruction>,
    map: HashMap<String, (i32, i32)>,
    aliases: HashMap<String, HashSet<String>>,
    positions: HashMap<(i32, i32), HashSet<String>>,
}

impl Map {
    fn add_position(&mut self, a: &str, pos: (i32, i32)) {
        self.map.insert(a.to_string(), pos.clone());
        if let Some(aliases) = self.positions.get_mut(&pos) {
            aliases.insert(a.to_string());
        } else {
            let mut set = HashSet::new();
            set.insert(a.to_string());
            self.positions.insert(pos.clone(), set);
        }

        let positions = self.positions.get_mut(&pos).unwrap();
        if let Some(aliases) = self.aliases.get(a) {
            for alias in aliases.iter() {
                self.map.insert(alias.to_string(), pos.clone());
                positions.insert(alias.to_string());
            }
        }

        let positions = positions.clone();
        for alias in positions {
            self.add_alias(a, &alias);
        }
    }

    fn alias_matches(&self, a: &str, b: &str) -> bool {
        if a == b {
            return true;
        }

        if let Some(aliases) = self.aliases.get(a) {
            if aliases.contains(b) {
                return true;
            }
        }
        if let Some(aliases) = self.aliases.get(b) {
            if aliases.contains(a) {
                return true;
            }
        }

        false
    }

    fn add_alias(&mut self, a: &str, b: &str) {
        if let Some(aliases) = self.aliases.get_mut(a) {
            aliases.insert(b.to_string());
        } else {
            let mut set = HashSet::new();
            set.insert(b.to_string());
            self.aliases.insert(a.to_string(), set);
        }
        if let Some(aliases) = self.aliases.get_mut(b) {
            aliases.insert(a.to_string());
        } else {
            let mut set = HashSet::new();
            set.insert(a.to_string());
            self.aliases.insert(b.to_string(), set);
        }
        if let Some(p) = self.map.get(a).cloned() {
            self.map.insert(b.to_string(), p);
        }
        if let Some(p) = self.map.get(b).cloned() {
            self.map.insert(a.to_string(), p);
        }
    }

    fn from_input(input: &str) -> Result<Self> {
        let mut map = Self::default();
        for line in input.split("\n") {
            if line.trim().len() == 0 {
                continue;
            }
            map.instructions.push(Instruction::from_str(line)?);
        }

        Ok(map)
    }

    /// Find symbolic aliases.
    fn find_symbolic_aliases(&mut self) {
        let instructions = self.instructions.clone();
        for i1 in &instructions {
            for i2 in &instructions {
                if let (
                    InstructionKind::Between(a1, b1, c1),
                    InstructionKind::Between(a2, b2, c2),
                ) = (&i1.kind, &i2.kind)
                {
                    match (
                        self.alias_matches(a1, a2),
                        self.alias_matches(b1, b2),
                        self.alias_matches(c1, c2),
                    ) {
                        (true, false, true) => self.add_alias(a1, a2),
                        (false, true, true) => self.add_alias(b1, b2),
                        (true, true, false) => self.add_alias(c1, c2),
                        _ => {}
                    }
                    match (self.alias_matches(b1, c2), self.alias_matches(b2, c1)) {
                        (true, true) => self.add_alias(a1, a2),
                        (_, _) => {}
                    }
                }
            }
        }
    }

    fn reduce(&mut self) -> Result<()> {
        self.find_symbolic_aliases();

        // Reduce.
        let mut made_connection: bool = true;
        while made_connection {
            made_connection = false;
            log::info!("Remaining: {}", self.remaining());

            let mut updated_instructions = self.instructions.clone();
            for instruction in &mut updated_instructions {
                if instruction.processed {
                    continue;
                }

                match &instruction.kind {
                    InstructionKind::Absolute(n, x, y) => {
                        self.map.insert(n.clone(), (*x, *y));
                        instruction.processed = true;
                        made_connection = true;
                    }
                    InstructionKind::Relative(n, x, y, a) => {
                        if let Some(p1) = self.map.get(a) {
                            self.add_position(n, (p1.0 + x, p1.1 + y));
                            instruction.processed = true;
                            made_connection = true;
                        }
                    }
                    InstructionKind::Between(n, a, b) => {
                        match (
                            self.map.get(n).cloned(),
                            self.map.get(a).cloned(),
                            self.map.get(b).cloned(),
                        ) {
                            (None, Some(p1), Some(p2)) => {
                                self.add_position(n, (p1.0.midpoint(p2.0), p1.1.midpoint(p2.1)));
                                instruction.processed = true;
                                made_connection = true;
                            }
                            (Some(p0), None, Some(p2)) => {
                                self.add_position(a, (p0.0 + (p0.0 - p2.0), p0.1 + (p0.1 - p2.1)));
                                instruction.processed = true;
                                made_connection = true;
                            }
                            (Some(p0), Some(p1), None) => {
                                self.add_position(b, (p0.0 + (p0.0 - p1.0), p0.1 + (p0.1 - p1.1)));
                                instruction.processed = true;
                                made_connection = true;
                            }
                            (None, Some(b_point), None) => {
                                if let Some(dist) =
                                    self.reduce_right(&instruction.kind, &b_point, 1)?
                                {
                                    // self.map.insert(b.clone(), p);
                                    // instruction.processed = true;
                                    // made_connection = true;
                                } else if let Some(dist) =
                                    self.reduce_left(&instruction.kind, &b_point, 1)?
                                {
                                    // self.map.insert(b.clone(), p);
                                    // instruction.processed = true;
                                    // made_connection = true;
                                }
                            }
                            (None, None, Some(c_point)) => {
                                if let Some(dist) =
                                    self.reduce_right(&instruction.kind, &c_point, 1)?
                                {
                                    // self.map.insert(b.clone(), p);
                                    // instruction.processed = true;
                                    // made_connection = true;
                                } else if let Some(dist) =
                                    self.reduce_left(&instruction.kind, &c_point, 1)?
                                {
                                    // self.map.insert(b.clone(), p);
                                    // instruction.processed = true;
                                    // made_connection = true;
                                }
                                // TODO
                                // if let Some(p) = self.reduce_right(&instruction.kind, b_point, 1)? {
                                //     self.map.insert(b.clone(), p);
                                //     instruction.processed = true;
                                //     made_connection = true;
                                // } else if let Some(p) =
                                //     self.reduce_right(&instruction.kind, 1)?
                                // {
                                //     self.map.insert(b.clone(), p);
                                //     instruction.processed = true;
                                //     made_connection = true;
                                // }
                            }
                            (Some(a_point), None, None) => {
                                if let Some(dist) =
                                    self.reduce_right(&instruction.kind, &a_point, 1)?
                                {
                                    // self.map.insert(b.clone(), p);
                                    // instruction.processed = true;
                                    // made_connection = true;
                                } else if let Some(dist) =
                                    self.reduce_left(&instruction.kind, &a_point, 1)?
                                {
                                    // self.map.insert(b.clone(), p);
                                    // instruction.processed = true;
                                    // made_connection = true;
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }

            self.instructions = updated_instructions;
            self.find_symbolic_aliases();
        }

        log::info!("Remaining: {}", self.remaining());

        Ok(())
    }

    /// If given a point: "A between B and C".
    /// Follow instructions like "B between A and D"
    /// Until at end.
    /// Returns distance between points.
    fn reduce_right(
        &mut self,
        instruction_kind: &InstructionKind,
        b_point: &(i32, i32),
        depth: i32,
    ) -> Result<Option<(i32, i32)>> {
        if depth > 1 {
            log::info!("DEPTH: {depth}");
        }
        // Try right.
        // b -> a -> c
        if let InstructionKind::Between(a, _b, c) = &instruction_kind {
            let instructions = self.instructions.clone();
            for instruction in &instructions {
                if let InstructionKind::Between(a1, b1, c1) = &instruction.kind {
                    if self.alias_matches(b1, a) && self.alias_matches(a1, c) {
                        todo!("reduce_right");
                        if let Some(p) = self.map.get(b1) {
                            todo!()
                        }
                        if let Some(p) = self.map.get(a1) {
                            todo!()
                        }
                        if let Some(p) = self.map.get(c1) {
                            todo!()
                        }

                        if let Some(p) = self.reduce_right(&instruction.kind, b_point, depth + 1)? {
                            return Ok(Some(p));
                        }
                    }
                }
            }
        }
        Ok(None)
    }

    fn reduce_left(
        &mut self,
        instruction_kind: &InstructionKind,
        b_point: &(i32, i32),
        depth: i32,
    ) -> Result<Option<(i32, i32)>> {
        // Try left.
        // b <- a <- c
        if let InstructionKind::Between(a, b, _c) = &instruction_kind {
            let instructions = self.instructions.clone();
            for instruction in &instructions {
                if let InstructionKind::Between(a1, b1, c1) = &instruction.kind {
                    if self.alias_matches(c1, a) && self.alias_matches(a1, b) {
                        todo!("reduce_left");
                        if let Some(p) = self.map.get(b1) {
                            todo!()
                        }
                        if let Some(p) = self.map.get(a1) {
                            todo!()
                        }
                        if let Some(p) = self.map.get(c1) {
                            todo!()
                        }

                        if let Some(p) = self.reduce_left(&instruction.kind, b_point, depth + 1)? {
                            return Ok(Some(p));
                        }
                    }
                }
            }
        }
        Ok(None)
    }

    fn remaining(&self) -> usize {
        self.instructions.iter().filter(|i| !i.processed).count()
    }

    fn shovel(&self) -> Result<(i32, i32)> {
        match self.map.get("SHOVEL") {
            Some(p) => Ok(p.clone()),
            None => bail!("NO SHOVEL"),
        }
    }
}

#[derive(Debug, Clone)]
enum InstructionKind {
    Absolute(String, i32, i32),
    Relative(String, i32, i32, String),
    Between(String, String, String),
}

#[derive(Debug, Clone)]
struct Instruction {
    kind: InstructionKind,
    processed: bool,
}

impl Instruction {
    fn from_str(input: &str) -> Result<Self> {
        let absolute = Regex::new(r"(.*) is at (.*),(.*)").unwrap();
        let relative = Regex::new(r"(.*) is (.*),(.*) from (.*)").unwrap();
        let between = Regex::new(r"(.*) is between (.*) and (.*)").unwrap();

        if let Some(caps) = absolute.captures(input) {
            log::debug!("ABS {} {:?}", input, caps);
            return Ok(Self {
                kind: InstructionKind::Absolute(
                    caps[1].to_string(),
                    caps[2].parse()?,
                    caps[3].parse()?,
                ),
                processed: false,
            });
        }
        if let Some(caps) = relative.captures(input) {
            log::debug!("REL {} {:?}", input, caps);
            return Ok(Self {
                kind: InstructionKind::Relative(
                    caps[1].to_string(),
                    caps[2].parse()?,
                    caps[3].parse()?,
                    caps[4].to_string(),
                ),
                processed: false,
            });
        }
        if let Some(caps) = between.captures(input) {
            log::debug!("B/W {} {:?}", input, caps);
            return Ok(Self {
                kind: InstructionKind::Between(
                    caps[1].to_string(),
                    caps[2].to_string(),
                    caps[3].to_string(),
                ),
                processed: false,
            });
        }

        bail!("Invalid variant: '{input}'")
    }
}
