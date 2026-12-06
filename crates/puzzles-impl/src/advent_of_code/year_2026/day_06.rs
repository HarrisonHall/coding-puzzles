//! Day 6.

use super::*;

use std::collections::BTreeSet;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let grid = Grid::from_str(input)?;
        log::debug!("Grid: {grid:?}");
        log::info!("Center: {}", grid.find_center()?);

        Ok(())
    }

    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut grid = Grid::from_str(input)?;
        log::debug!("Grid: {grid:?}");

        let center = grid.find_center()?;
        grid.set_position(center, Position::new(15_000, 15_000))?;
        grid.constrain_out(0, &grid.get_light_orders()?)?;
        grid.sanity_check(center)?;

        grid.flip_around_x(center)?;
        grid.rotate_clockwise_around(center)?;
        grid.flip_around_y(center)?;
        grid.rotate_clockwise_around(center)?;
        grid.sanity_check(center)?;

        // #[cfg(debug_assertions)]
        // {
        //     grid.translate_rotate_constraints(
        //         center,
        //         &[
        //             (1, Position::new(11, 20)),
        //             (2, Position::new(10, 22)),
        //             (3, Position::new(12, 20)),
        //         ],
        //     )?;
        //     log::info!("Pos: {:?}", grid.positioned_lights);
        //     log::info!("Steps: {:?}", grid.get_light_orders()?);
        //     log::info!("7 pos: {:?}", grid.get_position(7)?);
        // }

        // #[cfg(not(debug_assertions))]
        {
            grid.translate_rotate_constraints(
                center,
                &[
                    (1, Position::new(47, 30)),
                    (2, Position::new(29, 59)),
                    (3, Position::new(56, 35)),
                ],
            )?;
            log::info!("Pos: {:?}", grid.positioned_lights);
            log::info!("Steps: {:?}", grid.get_light_orders()?);
            log::info!("2026 pos: {:?}", grid.get_position(2026)?);
        }

        Ok(())
    }
}

type Light = u16;

#[derive(Default, Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct Position {
    x: u32,
    y: u32,
}

impl Position {
    pub fn new(x: u32, y: u32) -> Self {
        Self { x, y }
    }

    pub fn neighboring(&self, other: &Self) -> bool {
        (self.x <= other.x + 1 && self.x >= other.x.saturating_sub(1))
            && (self.y <= other.y + 1 && self.y >= other.y.saturating_sub(1))
    }
}

#[derive(Default, Debug, Clone)]
struct Grid {
    values: BTreeSet<Light>,
    mappings: HashMap<Light, BTreeSet<Light>>,
    light_positions: HashMap<Light, Position>,
    positioned_lights: HashMap<Position, Light>,
}

impl Grid {
    fn add_connection_bi(&mut self, a: Light, b: Light) {
        self.add_connection_uni(a, b);
        self.add_connection_uni(b, a);
    }

    fn add_connection_uni(&mut self, a: Light, b: Light) {
        self.values.insert(a);
        self.values.insert(b);
        if let Some(existing) = self.mappings.get_mut(&a) {
            existing.insert(b);
        } else {
            let mut connections = BTreeSet::new();
            connections.insert(b);
            self.mappings.insert(a, connections);
        }
    }

    fn remove_value(&mut self, a: Light) -> Result<()> {
        self.values.remove(&a);
        if let Some(connections) = self.mappings.remove(&a) {
            for other in &connections {
                if let Some(conns) = self.mappings.get_mut(other) {
                    conns.remove(&a);
                } else {
                    bail!("Not present...");
                }
            }
        } else {
            bail!("Cannot remove value: {a}");
        }

        Ok(())
    }

    fn from_str(all_connections: &str) -> Result<Self> {
        let mut grid = Self::default();

        for connections in all_connections.split("\n") {
            if connections.trim().len() == 0 {
                continue;
            }

            let mut parts = connections.split("-");
            let start = parts.next().unwrap().parse()?;
            let others = parts.next().unwrap();
            for other in others.split(",") {
                grid.add_connection_bi(start, other.parse()?);
            }
        }

        Ok(grid)
    }

    /// Find the center value.
    /// We can find the center by continually removing edges.
    fn find_center(&self) -> Result<Light> {
        let mut grid = self.clone();
        while grid.values.len() > 1 {
            let min_connections = grid
                .mappings
                .iter()
                .map(|(_, connections)| connections.len())
                .min()
                .unwrap();
            let mut to_remove = Vec::new();
            for (a, connections) in &grid.mappings {
                if connections.len() == min_connections {
                    to_remove.push(*a);
                }
            }
            for other in to_remove {
                grid.remove_value(other)?;
            }
        }

        Ok(*grid.values.iter().next().unwrap())
    }

    fn set_position(&mut self, a: Light, pos: Position) -> Result<()> {
        if self.light_positions.contains_key(&a) {
            bail!("Position already set for {a}");
        }
        if self.positioned_lights.contains_key(&pos) {
            bail!("Position {pos:?} already set.");
        }
        self.light_positions.insert(a, pos);
        self.positioned_lights.insert(pos, a);
        Ok(())
    }

    fn unset_position(&mut self, a: Light, pos: Position) -> Result<()> {
        self.light_positions.remove(&a);
        self.positioned_lights.remove(&pos);
        Ok(())
    }

    #[allow(unused)]
    fn constrain_val(&mut self, a: Light) -> Result<()> {
        let neighbors = self.mappings.get(&a).unwrap().clone();
        let position = self.get_position(a)?;
        // log::debug!("Constraining {a} @ {:?}", position);
        log::info!("Constraining {a} @ {:?}", position);
        for &neighbor in &neighbors {
            if self.is_positioned(neighbor) {
                if self.currently_satisifed(neighbor)? {
                    continue;
                }
                bail!("{neighbor} positioned but not satisifed.");
            }

            log::debug!("Placing {neighbor} by {a} ({position:?})");

            for dir in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
                let x: i32 = position.x as i32 + dir.0;
                let y: i32 = position.y as i32 + dir.1;
                if x < 0 || y < 0 {
                    continue;
                }

                let new_position = Position::new(x as u32, y as u32);
                if !self.is_open(new_position) {
                    continue;
                }

                if self.set_position(neighbor, new_position).is_ok() {
                    if self.constrain_val(neighbor).is_ok() {
                        return Ok(());
                    }
                }
                self.unset_position(neighbor, new_position)?;
            }

            bail!("Failed to place: {a}.");
        }

        for &neighbor in &neighbors {
            if !self.completely_satisifed(neighbor)? {
                bail!("{neighbor} not completely satisfied.");
            }
        }

        Ok(())
    }

    fn currently_satisifed(&self, a: Light) -> Result<bool> {
        let neighbors = self.mappings.get(&a).unwrap();
        let pos = self.get_position(a)?;
        for other in neighbors {
            if let Ok(other_pos) = self.get_position(*other) {
                if !pos.neighboring(&other_pos) {
                    return Ok(false);
                }
            }
        }

        Ok(true)
    }

    fn completely_satisifed(&self, a: Light) -> Result<bool> {
        let neighbors = self.mappings.get(&a).unwrap();
        let pos = self.get_position(a)?;
        for other in neighbors {
            if let Ok(other_pos) = self.get_position(*other) {
                if !pos.neighboring(&other_pos) {
                    return Ok(false);
                }
            } else {
                return Ok(false);
            }
        }

        Ok(true)
    }

    fn get_position(&self, a: Light) -> Result<Position> {
        match self.light_positions.get(&a) {
            Some(p) => Ok(*p),
            None => bail!("Light {a} not positioned."),
        }
    }

    fn is_positioned(&self, a: Light) -> bool {
        self.light_positions.contains_key(&a)
    }

    fn is_open(&self, pos: Position) -> bool {
        !self.positioned_lights.contains_key(&pos)
    }

    // fn get_lights_in_radius(&self, radius: usize) -> Result<Vec<Light>> {
    //     let mut grid_len = self.values.len().isqrt();
    //     let mut steps_left = (self.values.len().isqrt() / 2) - (radius + 1);
    //     // assert!((steps_left * 2 + 1) * (steps_left * 2 + 1) == self.values.len());
    //     log::debug!("R={} steps={}", radius, steps_left);

    //     let mut grid = self.clone();
    //     while grid.values.len() > 1 {
    //         let min_connections = grid
    //             .mappings
    //             .iter()
    //             .map(|(_, connections)| connections.len())
    //             .min()
    //             .unwrap();
    //         let mut in_layer = Vec::new();
    //         for (a, connections) in &grid.mappings {
    //             if connections.len() == min_connections {
    //                 in_layer.push(*a);
    //             }
    //         }
    //         if steps_left == 0 {
    //             return Ok(in_layer);
    //         }
    //         steps_left -= 1;
    //         for other in in_layer {
    //             grid.remove_value(other)?;
    //         }
    //     }

    //     bail!("Invalid radius");
    // }

    fn get_light_orders(&self) -> Result<Vec<Vec<Light>>> {
        let mut order = Vec::new();

        let mut grid = self.clone();
        while grid.values.len() > 1 {
            let min_connections = grid
                .mappings
                .iter()
                .map(|(_, connections)| connections.len())
                .min()
                .unwrap();
            let mut in_layer = Vec::new();
            for (a, connections) in &grid.mappings {
                if connections.len() == min_connections {
                    in_layer.push(*a);
                }
            }
            for &other in &in_layer {
                grid.remove_value(other)?;
            }
            order.push(in_layer);
        }

        order.reverse();

        Ok(order)
    }

    fn constrain_out(&mut self, depth: usize, order: &Vec<Vec<Light>>) -> Result<()> {
        if depth >= order.len() {
            return Ok(());
        }

        let lights = &order[depth];
        let mut placed_lights = Vec::new();

        for &light in lights {
            // Skip positions lights.
            if self.is_positioned(light) {
                continue;
            }

            let neighbors = self.mappings.get(&light).unwrap().clone();
            let mut placed = false;
            'neighbor_placement: for neighbor in neighbors {
                // Place by neighbor.
                if !self.is_positioned(neighbor) {
                    continue;
                }
                let neighbor_pos = self.light_positions.get(&neighbor).unwrap().clone();

                for dir in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
                    let x: i32 = neighbor_pos.x as i32 + dir.0;
                    let y: i32 = neighbor_pos.y as i32 + dir.1;
                    if x < 0 || y < 0 {
                        continue;
                    }

                    let new_position = Position::new(x as u32, y as u32);
                    if !self.is_open(new_position) {
                        continue;
                    }

                    self.set_position(light, new_position)?;
                    if !self.currently_satisifed(light)? {
                        self.unset_position(light, new_position).ok();
                        continue;
                    }

                    if self.constrain_out(depth, order).is_ok() {
                        placed_lights.push(lights);
                        // continue 'light_placement;
                        placed = true;
                        break 'neighbor_placement;
                    } else {
                        self.unset_position(light, new_position).ok();
                    }
                }
            }

            if !placed {
                bail!("Could not place");
            }
        }

        if placed_lights.len() == 0 {
            self.constrain_out(depth + 1, order)?;
            // TODO: Unset?
        }

        Ok(())
    }

    fn translate_rotate_constraints(
        &mut self,
        center: Light,
        constraints: &[(Light, Position)],
    ) -> Result<()> {
        for flip_x in 0..2 {
            let mut grid = self.clone();
            if flip_x == 1 {
                grid.flip_around_x(center)?;
            }
            for flip_y in 0..2 {
                let mut grid = grid.clone();
                if flip_y == 1 {
                    grid.flip_around_y(center)?;
                }
                for rot in 0..4 {
                    let mut grid = grid.clone();
                    log::info!("flipx={} flip_y={} rot={}", flip_x == 1, flip_y == 1, rot);

                    grid.translate_to_make(center, Position::new(20_000, 20_000))?;
                    if rot == 0 {
                        log::info!("NOT ROT");
                    }
                    for _ in 0..rot {
                        grid.rotate_clockwise_around(center)?;
                        log::info!("ROTTED");
                    }

                    grid.sanity_check(center)?;

                    // log::info!("{rot}th rotation.");

                    // log::info!(
                    //     "Translating to satisfy {:?} {:?}.",
                    //     constraints[0].0,
                    //     constraints[0].1
                    // );
                    if grid
                        .translate_to_make(constraints[0].0, constraints[0].1)
                        .is_err()
                    {
                        log::warn!("Could not translate.");
                        continue;
                    }
                    // log::debug!("Grid {:?}.", self.light_positions);

                    let matching_constraints = constraints
                        .iter()
                        .filter(|(l, p)| grid.get_position(*l).unwrap() == *p)
                        .count();
                    if matching_constraints == constraints.len() {
                        log::info!(
                            "MATCHED flipx={} flip_y={} rot={}",
                            flip_x == 1,
                            flip_y == 1,
                            rot
                        );
                        *self = grid;
                        return Ok(());
                    } else {
                        log::info!("Only satisfies {matching_constraints} matching_constraints.");
                        // if matching_constraints == 2 {
                        //     if grid
                        //         .translate_rotate_constraints(center, constraints)
                        //         .is_ok()
                        //     {
                        //         *self = grid;
                        //         log::info!("HUH>?");
                        //         return Ok(());
                        //     }
                        // }
                    }
                }
            }
        }

        bail!("Failed to satisfy!");
    }

    fn translate_to_make(&mut self, light: Light, target_position: Position) -> Result<()> {
        let mut grid = self.clone();
        let center_pos = self.get_position(light)?;
        // log::info!("Center pos: {:?}", center_pos);
        let dx: i32 = target_position.x as i32 - center_pos.x as i32;
        let dy: i32 = target_position.y as i32 - center_pos.y as i32;
        for light in self.mappings.keys() {
            let light_pos = self.get_position(*light)?;
            let new_x = light_pos.x as i32 + dx;
            let new_y = light_pos.y as i32 + dy;
            if new_x < 0 || new_y < 0 {
                bail!("Doesn't fit: {} {} x({} {}).", new_x, new_y, dx, dy);
            }
            // grid.unset_position(*light, light_pos)?;
            let new_position = Position::new(new_x as u32, new_y as u32);
            grid.unset_position(*light, new_position)?;
            grid.set_position(*light, new_position)?;
        }

        *self = grid;

        Ok(())
    }

    fn rotate_clockwise_around(&mut self, center: Light) -> Result<()> {
        let mut grid = self.clone();
        let center_pos = self.get_position(center)?;
        for light in self.mappings.keys() {
            let light_pos = self.get_position(*light)?;
            let dx: i32 = light_pos.x as i32 - center_pos.x as i32;
            let dy: i32 = light_pos.y as i32 - center_pos.y as i32;
            let new_x = center_pos.x as i32 + dy;
            let new_y = center_pos.y as i32 + dx;
            if new_x < 0 || new_y < 0 {
                bail!("Doesn't fit.");
            }
            // grid.unset_position(*light, light_pos)?;
            let new_position = Position::new(new_x as u32, new_y as u32);
            grid.unset_position(*light, new_position)?;
            grid.set_position(*light, new_position)?;
        }

        *self = grid;

        Ok(())
    }

    fn flip_around_x(&mut self, center: Light) -> Result<()> {
        let mut grid = self.clone();
        let center_pos = self.get_position(center)?;
        for light in self.mappings.keys() {
            let light_pos = self.get_position(*light)?;
            let dx: i32 = light_pos.x as i32 - center_pos.x as i32;
            let new_x = center_pos.x as i32 - dx;
            let new_y = light_pos.y as i32;
            if new_x < 0 || new_y < 0 {
                bail!("Doesn't fit.");
            }
            // grid.unset_position(*light, light_pos)?;
            let new_position = Position::new(new_x as u32, new_y as u32);
            grid.unset_position(*light, new_position)?;
            grid.set_position(*light, new_position)?;
        }

        *self = grid;

        Ok(())
    }

    fn flip_around_y(&mut self, center: Light) -> Result<()> {
        let mut grid = self.clone();
        let center_pos = self.get_position(center)?;
        for light in self.mappings.keys() {
            let light_pos = self.get_position(*light)?;
            let dy: i32 = light_pos.y as i32 - center_pos.y as i32;
            let new_x = light_pos.x as i32;
            let new_y = center_pos.y as i32 - dy;
            if new_x < 0 || new_y < 0 {
                bail!("Doesn't fit.");
            }
            // grid.unset_position(*light, light_pos)?;
            let new_position = Position::new(new_x as u32, new_y as u32);
            grid.unset_position(*light, new_position)?;
            grid.set_position(*light, new_position)?;
        }

        *self = grid;

        Ok(())
    }

    /// Check that solution actually forms grid.
    fn sanity_check(&mut self, center: Light) -> Result<()> {
        let center_pos = self.get_position(center)?;
        // if self.light_positions.len() != self.positioned_lights.len() {
        //     bail!("L<->P fail");
        // }

        let within = (self.light_positions.len().isqrt() / 2) as u32;

        for light in self.mappings.keys() {
            let pos = self.get_position(*light)?;
            if pos.x > center_pos.x + within || pos.x < center_pos.x - within {
                bail!("X invalid");
            }
            if pos.y > center_pos.y + within || pos.y < center_pos.y - within {
                bail!("Y invalid");
            }
        }

        Ok(())
    }

    // fn constrain_out(&mut self, light: Light) -> Result<()> {
    //     let neighbors = self.mappings.get(&light).unwrap().clone();
    //     for &neighbor in &neighbors {
    //         if self.is_positioned(neighbor) {
    //             if !self.currently_satisifed(neighbor)? {
    //                 bail!("Neighbor not satisfied.");
    //             }
    //             continue;
    //         }

    //         for dir in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
    //             let x: i32 = position.x as i32 + dir.0;
    //             let y: i32 = position.y as i32 + dir.1;
    //             if x < 0 || y < 0 {
    //                 continue;
    //             }

    //             let new_position = Position::new(x as u32, y as u32);
    //             if !self.is_open(new_position) {
    //                 continue;
    //             }

    //             if self.set_position(neighbor, new_position).is_ok() {
    //                 if self.constrain_val(neighbor).is_ok() {
    //                     return Ok(());
    //                 }
    //             }
    //             self.unset_position(neighbor, new_position)?;
    //         }
    //     }

    //     Ok(())
    // }
}
