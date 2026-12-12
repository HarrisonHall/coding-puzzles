//! Day 12.

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let puzzle = Puzzle::from_str(input)?;
        // log::info!("Best: {}", puzzle.solution_p1(1)?);
        log::info!("Best: {}", puzzle.solution_p1(8)?);
        // log::info!("Best: {}", puzzle.solution_p1_backwards(1)?);
        // log::info!("Best: {}", puzzle.solution_p1(8)?);
        Ok(())
    }

    fn solution_part2(&self, _input: &str) -> anyhow::Result<()> {
        Ok(())
    }
}

#[derive(Debug, Default, Clone)]
struct Puzzle {
    rooms: HashMap<u8, Room>,
    width: usize,
}

impl Puzzle {
    fn from_str(input: &str) -> Result<Self> {
        let mut rooms = HashMap::new();

        let room_name_re = Regex::new("Room \"(.*)\":").unwrap();
        let mut room_width = 0;

        let mut lines = input.split("\n");
        loop {
            let line = lines.next();
            if line.is_none() {
                break;
            }

            let room_name: u8;
            if let Some(caps) = room_name_re.captures(line.unwrap()) {
                room_name = caps[1].chars().next().unwrap() as u8;
            } else {
                bail!("Not a room name: '{:?}'", line);
            }

            lines.next();
            let mut line = lines.next();

            let mut recursive = String::new();
            let width = line.unwrap().len();
            for _ in 0..width {
                recursive += line.unwrap();
                line = lines.next();
            }

            let mut line = lines.next();

            let mut mundane = String::new();
            let width = line.unwrap().len();
            for _ in 0..width {
                mundane += line.unwrap();
                line = lines.next();
            }

            log::debug!("Adding room: {}.", room_name as char);
            rooms.insert(room_name, Room::from_strs(&recursive, &mundane, width)?);

            if room_width == 0 {
                room_width = width;
            } else {
                if room_width != width {
                    bail!("Widths don't match.");
                }
            }

            lines.next();
        }

        Ok(Self {
            rooms,
            width: room_width,
        })
    }

    fn get_tile(&self, pos: Position, depth: usize) -> Result<Tile> {
        if pos.x < 0 || pos.y < 0 {
            return Ok(Tile::Wall);
        }

        let tile = self.get_tile_inner(b'T', pos, depth)?;

        // log::debug!("<{},{}> = {:?}", pos.x, pos.y, tile);

        Ok(tile)
    }

    fn get_tile_inner(&self, room: u8, pos: Position, depth: usize) -> Result<Tile> {
        if pos.x < 0 || pos.y < 0 {
            bail!("Invalid pos: {pos:?}");
        }

        // let x_idx = pos.x as usize / self.width.pow(depth as u32);
        // let y_idx = pos.y as usize / self.width.pow(depth as u32);
        if let Some(room) = self.rooms.get(&room) {
            if depth == 0 {
                // log::debug!("Depth {}: mundane -> <{}, {}>", depth, x_idx, y_idx);
                // log::debug!("Depth {}: mundane -> <{pos:?}>", depth);
                return room.get_mundane(pos);
                // return room.get_mundane(Position::new(x_idx as i32, y_idx as i32));
            } else {
                let x_idx = pos.x as usize / self.width.pow(depth as u32);
                let y_idx = pos.y as usize / self.width.pow(depth as u32);
                // log::debug!(
                //     "Depth {}: recursive -> <{}, {}> (from {pos:?})",
                //     depth,
                //     x_idx,
                //     y_idx
                // );
                let next_room = room.get_recursive(Position::new(x_idx as i32, y_idx as i32))?;
                // return self.get_tile_inner(next_room, pos, depth - 1);
                return self.get_tile_inner(
                    next_room,
                    Position::new(
                        pos.x - (x_idx * self.width.pow(depth as u32)) as i32,
                        pos.y - (y_idx * self.width.pow(depth as u32)) as i32,
                    ),
                    depth - 1,
                );
            }
        } else {
            bail!("Invalid room: {room}");
        }
    }

    fn solution_p1(&self, expansion: usize) -> Result<usize> {
        let height = self.width.pow(expansion as u32 + 1) - 1;

        let mut best = usize::MAX;
        let mut visits = HashMap::new();
        for start_y in 0..height {
            // visits.clear();
            let start_pos = Position::new(0, start_y as i32);
            visits.insert(start_pos, usize::MAX);

            // log::info!("Start: {:?}", self.get_tile(start_pos, expansion)?);
            // continue;

            let new_best = self.solution_p1_inner(
                start_pos,
                expansion,
                Position::new(0, start_y as i32),
                &mut visits,
            )?;

            if let Some(new_best) = new_best {
                if new_best < best {
                    best = best.min(new_best);
                    log::info!("BEST: {best}");
                }
            }
        }

        Ok(best)
    }

    fn solution_p1_backwards(&self, expansion: usize) -> Result<usize> {
        let height = self.width.pow(expansion as u32 + 1) - 1;

        let mut best = usize::MAX;
        let mut visits = HashMap::new();
        // visits.clear();
        for start_y in 0..height {
            for start_x in height..0 {
                // let start_pos = Position::new(0, start_y as i32);
                let start_pos = Position::new(start_x as i32, start_y as i32);
                visits.insert(start_pos, usize::MAX);

                let new_best = self.solution_p1_inner(
                    start_pos,
                    expansion,
                    Position::new(0, start_y as i32),
                    &mut visits,
                )?;

                if let Some(new_best) = new_best {
                    if new_best < best {
                        best = best.min(new_best);
                        log::info!("BEST: {best}");
                    }
                }
            }
        }

        Ok(best)
    }

    fn solution_p1_inner(
        &self,
        start: Position,
        expansion: usize,
        pos: Position,
        visits: &mut HashMap<Position, usize>,
    ) -> Result<Option<usize>> {
        if pos.y > start.y.saturating_add(1024 * 2) || pos.y < start.y.saturating_sub(1024 * 2) {
            // log::debug!("Stopping recursion!");
            return Ok(None);
        }

        // log::info!("Checking {},{}", pos.x, pos.y);
        if pos != start {
            if let Some(dist) = visits.get(&pos) {
                return Ok(Some(*dist));
            }
        }
        if let Tile::Wall = self.get_tile(pos, expansion)? {
            return Ok(None);
        }
        // log::info!("Checking {},{}", pos.x, pos.y);

        if pos.x as usize == (self.width.pow(expansion as u32 + 1)) - 1 {
            log::error!("END {pos:?}");
            visits.insert(pos, 0);
            return Ok(Some(0));
        }

        let mut shortest = usize::MAX;
        visits.insert(pos, shortest);
        for x in [1, -1] {
            let neighbor = Position::new(pos.x + x, pos.y);
            if let Some(neighbor_dist) =
                self.solution_p1_inner(start, expansion, neighbor, visits)?
            {
                shortest = shortest.min(neighbor_dist.saturating_add(1));
            }
        }
        for y in [1, -1] {
            let neighbor = Position::new(pos.x, pos.y + y);
            if let Some(neighbor_dist) =
                self.solution_p1_inner(start, expansion, neighbor, visits)?
            {
                shortest = shortest.min(neighbor_dist.saturating_add(1));
            }
        }
        visits.insert(pos, shortest);

        Ok(Some(shortest))
    }

    fn solution_p1_inner_iter(
        &self,
        start: Position,
        expansion: usize,
        pos: Position,
        visits: &mut HashMap<Position, usize>,
    ) -> Result<Option<usize>> {
        // log::debug!("Checking {},{}", pos.x, pos.y);
        if pos != start {
            if let Some(dist) = visits.get(&pos) {
                return Ok(Some(*dist));
            }
        }
        if let Tile::Wall = self.get_tile(pos, expansion)? {
            return Ok(None);
        }
        // log::info!("Checking {},{}", pos.x, pos.y);

        if pos.x as usize == (self.width.pow(expansion as u32 + 1)) - 1 {
            log::error!("END {pos:?}");
            visits.insert(pos, 0);
            return Ok(Some(0));
        }

        let mut shortest = usize::MAX;
        visits.insert(pos, shortest);
        for x in [1, -1] {
            let neighbor = Position::new(pos.x + x, pos.y);
            if let Some(neighbor_dist) =
                self.solution_p1_inner(start, expansion, neighbor, visits)?
            {
                shortest = shortest.min(neighbor_dist.saturating_add(1));
            }
        }
        for y in [1, -1] {
            let neighbor = Position::new(pos.x, pos.y + y);
            if let Some(neighbor_dist) =
                self.solution_p1_inner(start, expansion, neighbor, visits)?
            {
                shortest = shortest.min(neighbor_dist.saturating_add(1));
            }
        }
        visits.insert(pos, shortest);

        Ok(Some(shortest))
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Room {
    recursive: Vec<u8>,
    mundane: Vec<u8>,
    width: usize,
}

impl Room {
    fn from_strs(
        recursive: impl AsRef<str>,
        mundane: impl AsRef<str>,
        width: usize,
    ) -> Result<Self> {
        if recursive.as_ref().len() != mundane.as_ref().len() {
            bail!(
                "Recursive != Mundane: recursive={} mundane={}",
                recursive.as_ref().len(),
                mundane.as_ref().len(),
            );
        }
        if recursive.as_ref().len() != width * width {
            bail!(
                "Invalid width! width={} actual={}",
                width * width,
                recursive.as_ref().len(),
            );
        }

        Ok(Self {
            recursive: recursive.as_ref().chars().map(|c| c as u8).collect(),
            mundane: mundane.as_ref().chars().map(|c| c as u8).collect(),
            width,
        })
    }

    fn get_recursive(&self, pos: Position) -> Result<u8> {
        if pos.x < 0 || pos.y < 0 {
            bail!("Invalid recursion position: {pos:?}");
        }

        let idx: usize = (pos.y as usize) * self.width + pos.x as usize;
        if idx >= self.recursive.len() {
            bail!(
                "Invalid idx rec pos={pos:?} idx={idx} len={}",
                self.recursive.len()
            );
        }

        Ok(self.recursive[idx])
    }

    fn get_mundane(&self, pos: Position) -> Result<Tile> {
        if pos.x < 0 || pos.y < 0 {
            return Ok(Tile::Wall);
        }

        let idx: usize = (pos.y as usize) * self.width + pos.x as usize;
        if idx >= self.mundane.len() {
            bail!(
                "Invalid idx mun pos={pos:?} idx={idx} len={}",
                self.mundane.len()
            );
        }

        Ok(Tile::from_u8(self.mundane[idx])?)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
enum Tile {
    Wall,
    Space,
}

impl Tile {
    fn from_u8(val: u8) -> Result<Self> {
        Ok(match val {
            b'.' => Self::Space,
            b'#' => Self::Wall,
            _ => bail!("Cannot process tile: '{val}'."),
        })
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
struct Position {
    x: i32,
    y: i32,
}

impl Position {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}
