//! Day 10.

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let puzzle = Puzzle::from_str(input)?;
        log::info!("Puzzle:\n{}", puzzle.print()?);
        log::info!("Solution: {}", puzzle.solution_p1()?);
        Ok(())
    }

    fn solution_part2(&self, _input: &str) -> anyhow::Result<()> {
        Ok(())
    }
}

#[derive(Debug, Default, Clone)]
struct Puzzle {
    regions: Vec<Region>,
}

impl Puzzle {
    fn from_str(input: &str) -> Result<Self> {
        let mut puzzle = Self::default();

        let mut region = Region::default();
        for line in input.split("\n") {
            if line.trim().len() == 0 {
                puzzle.regions.push(region.clone());
                region = Region::default();
                continue;
            }
            region.add_row(line)?;
        }

        Ok(puzzle)
    }

    fn print(&self) -> Result<String> {
        let mut total = String::new();
        for region in &self.regions {
            total += &region.print()?;
            total += "\n";
        }
        Ok(total)
    }

    fn solution_p1(&self) -> Result<usize> {
        let mut total = 1usize;
        for region in &self.regions {
            let sol = region.solution_p1()? - 1;
            log::info!("S: {}", sol);
            total *= sol;
        }
        Ok(total)
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct Region {
    tiles: HashMap<Position, Tile>,
    rows: usize,
    cols: usize,
}

impl Region {
    fn solution_p1(&self) -> Result<usize> {
        let mut solutions = HashMap::new();
        let robots = self.robots();
        let shelters = self.shelters();
        for robot in &robots {
            'shelter_loop: for shelter in &shelters {
                let mut q = Vec::new();
                let mut dist = HashMap::<Position, usize>::new();
                // let mut prev = HashMap::<Position, usize>::new();

                for j in 0..self.rows {
                    for i in 0..self.cols {
                        let pos = Position::new(i as i32, j as i32);
                        let tile = self.tiles.get(&pos).unwrap().clone();
                        match tile {
                            Tile::Crystal => {}
                            _ => {
                                dist.insert(pos, usize::MAX);
                                // prev.insert(pos, usize::MAX);
                                q.push(pos);
                            }
                        }
                    }
                }
                dist.insert(*robot, 0);

                while q.len() > 0 {
                    let mut min_idx = None;
                    let mut min_val = usize::MAX;
                    for (i, o) in q.iter().enumerate() {
                        if let Some(d) = dist.get(o) {
                            if *d < min_val {
                                min_idx = Some(i);
                                min_val = *d;
                            }
                        } else {
                            bail!("Invalid idx");
                        }
                    }
                    let u: Position = match min_idx {
                        Some(idx) => *q.get(idx).unwrap(),
                        None => {
                            // log::error!("No min");
                            continue 'shelter_loop;
                        }
                    };
                    q.remove(min_idx.unwrap());

                    if u == *shelter {
                        log::info!("MIN: {min_val}");
                        solutions.insert((*robot, *shelter), min_val);
                    }

                    for i in [-1, 1] {
                        let neighbor_pos = Position::new(u.x + i, u.y + 0);
                        if let Some(neighbor) = self.tiles.get(&neighbor_pos) {
                            if *neighbor == Tile::Crystal {
                                continue;
                            }

                            let alt = min_val + 1;
                            // log::info!("ALT {alt}");
                            if alt < *dist.get(&neighbor_pos).unwrap() {
                                dist.insert(neighbor_pos, alt);
                                // prev.insert(neighbor_pos, min_val);
                            }
                        }
                    }
                    for j in [-1, 1] {
                        let neighbor_pos = Position::new(u.x + 0, u.y + j);
                        if let Some(neighbor) = self.tiles.get(&neighbor_pos) {
                            if *neighbor == Tile::Crystal {
                                continue;
                            }

                            let alt = min_val + 1;
                            log::info!("ALT {alt}");
                            if alt < *dist.get(&neighbor_pos).unwrap() {
                                dist.insert(neighbor_pos, alt);
                                // prev.insert(neighbor_pos, min_val);
                            }
                        }
                    }
                }
            }
        }

        log::info!("SOLS: {:?}", solutions);
        if solutions.len() == shelters.len() {
            return Ok(solutions.iter().fold(1, |acc, (_, v)| acc + (*v)));
        }

        bail!("Too many solutions!")
    }

    fn solution_p2(&self) -> Result<usize> {
        let mut all_dists = HashMap::new();
        {
            let mut solutions = HashMap::new();
            let robots = self.robots();
            let shelters = self.shelters();
            'robot_loop: for robot in &robots {
                'shelter_loop: for shelter in &shelters {
                    let mut q = Vec::new();
                    let mut dist = HashMap::<Position, usize>::new();
                    // let mut prev = HashMap::<Position, usize>::new();

                    for j in 0..self.rows {
                        for i in 0..self.cols {
                            let pos = Position::new(i as i32, j as i32);
                            let tile = self.tiles.get(&pos).unwrap().clone();
                            match tile {
                                Tile::Crystal => {}
                                _ => {
                                    dist.insert(pos, usize::MAX);
                                    // prev.insert(pos, usize::MAX);
                                    q.push(pos);
                                }
                            }
                        }
                    }
                    dist.insert(*robot, 0);

                    while q.len() > 0 {
                        let mut min_idx = None;
                        let mut min_val = usize::MAX;
                        for (i, o) in q.iter().enumerate() {
                            if let Some(d) = dist.get(o) {
                                if *d < min_val {
                                    min_idx = Some(i);
                                    min_val = *d;
                                }
                            } else {
                                bail!("Invalid idx");
                            }
                        }
                        let u: Position = match min_idx {
                            Some(idx) => *q.get(idx).unwrap(),
                            None => {
                                // log::error!("No min");
                                continue 'shelter_loop;
                            }
                        };
                        q.remove(min_idx.unwrap());

                        if u == *shelter {
                            log::info!("MIN: {min_val}");
                            solutions.insert((*robot, *shelter), min_val);
                            all_dists.insert((*robot, *shelter), dist);
                            continue 'robot_loop;
                        }

                        for i in [-1, 1] {
                            let neighbor_pos = Position::new(u.x + i, u.y + 0);
                            if let Some(neighbor) = self.tiles.get(&neighbor_pos) {
                                if *neighbor == Tile::Crystal {
                                    continue;
                                }

                                let alt = min_val + 1;
                                // log::info!("ALT {alt}");
                                if alt < *dist.get(&neighbor_pos).unwrap() {
                                    dist.insert(neighbor_pos, alt);
                                    // prev.insert(neighbor_pos, min_val);
                                }
                            }
                        }
                        for j in [-1, 1] {
                            let neighbor_pos = Position::new(u.x + 0, u.y + j);
                            if let Some(neighbor) = self.tiles.get(&neighbor_pos) {
                                if *neighbor == Tile::Crystal {
                                    continue;
                                }

                                let alt = min_val + 1;
                                log::info!("ALT {alt}");
                                if alt < *dist.get(&neighbor_pos).unwrap() {
                                    dist.insert(neighbor_pos, alt);
                                    // prev.insert(neighbor_pos, min_val);
                                }
                            }
                        }
                    }
                }
            }
        }

        todo!()
    }

    fn robots(&self) -> Vec<Position> {
        let mut total = Vec::new();
        for j in 0..self.rows {
            for i in 0..self.cols {
                if *self.tiles.get(&Position::new(i as i32, j as i32)).unwrap() == Tile::Robot {
                    total.push(Position::new(i as i32, j as i32));
                }
            }
        }
        total
    }

    fn shelters(&self) -> Vec<Position> {
        let mut total = Vec::new();
        for j in 0..self.rows {
            for i in 0..self.cols {
                if *self.tiles.get(&Position::new(i as i32, j as i32)).unwrap() == Tile::Shelter {
                    total.push(Position::new(i as i32, j as i32));
                }
            }
        }
        total
    }

    fn add_row(&mut self, row: &str) -> Result<()> {
        for (i, c) in row.chars().enumerate() {
            self.tiles.insert(
                Position::new(i as i32, self.rows as i32),
                Tile::from_char(c)?,
            );
            self.cols = self.cols.max(i + 1);
        }
        self.rows += 1;

        Ok(())
    }

    fn print(&self) -> Result<String> {
        let mut total = String::new();
        for j in 0..self.rows {
            for i in 0..self.cols {
                total += match self.tiles.get(&Position::new(i as i32, j as i32)) {
                    Some(t) => t.as_str(),
                    None => bail!("Invalid position: {i},{j}"),
                }
            }
            total += "\n";
        }
        Ok(total)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl Tile {
    fn from_char(c: char) -> Result<Self> {
        Ok(match c {
            '.' => Self::Path,
            '#' => Self::Crystal,
            '@' => Self::Robot,
            'S' => Self::Shelter,
            _ => bail!("Invalid char: '{c}'"),
        })
    }

    fn as_str(&self) -> &'static str {
        match self {
            Self::Path => ".",
            Self::Crystal => "#",
            Self::Robot => "@",
            Self::Shelter => "S",
        }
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
