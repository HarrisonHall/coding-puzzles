//! Day 8.
//! 8711431036 is too low for pt 2.

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut board = Board::from_str(input)?;
        log::info!("{}", board.print()?);
        board.reduce()?;
        log::info!("{}", board.print()?);
        log::info!("Cost: {}", board.cost()?);
        Ok(())
    }

    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut board = Board::from_str(input)?;
        log::info!("{}", board.print()?);
        board.reduce()?;
        log::info!("{}", board.print()?);
        // board.guess()?;
        board.guess_v2()?;
        log::info!("{}", board.print()?);
        log::info!("Cost: {}", board.cost()?);
        Ok(())
    }
}

#[derive(Debug, Default, Clone)]
struct Board {
    // traces: BTreeMap<Position, Trace>,
    traces: HashMap<Position, Trace>,
    visits: BTreeMap<Position, bool>,
    width: i32,
    height: i32,
}

impl Board {
    fn from_str(input: &str) -> Result<Self> {
        let mut board = Board::default();

        let mut width = 0;
        let mut height = 0;
        for (i, line) in input.split("\n").enumerate() {
            let line = line.trim();
            if line.len() == 0 {
                continue;
            }

            height = height.max(i as i32 + 1);
            for (j, c) in line.chars().enumerate() {
                width = width.max(j as i32 + 1);
                board.traces.insert(
                    Position::new(j as i32 + 1, i as i32 + 1),
                    Trace::from_char(c)?,
                );
            }
        }

        board.width = width;
        board.height = height;

        Ok(board)
    }

    #[allow(unused)]
    fn size(&self) -> usize {
        ((self.width - 1) * (self.height - 1)) as usize
    }

    fn get_trace(&self, pos: Position) -> Option<Trace> {
        match self.traces.get(&pos) {
            Some(trace) => Some(trace.clone()),
            None => None,
        }
    }

    fn reduce(&mut self) -> Result<()> {
        let mut iter = 0usize;
        let mut had_changes = true;
        while had_changes {
            had_changes = false;
            iter += 1;

            let mut traces = self.traces.clone();
            for (pos, trace) in traces.iter_mut() {
                if *trace != Trace::Unknown {
                    continue;
                }

                // Check corner.
                if iter == 1 {
                    // Top left:
                    if let (None, None) = (
                        self.get_trace(Position::new(pos.x - 1, pos.y)),
                        self.get_trace(Position::new(pos.x, pos.y - 1)),
                    ) {
                        *trace = Trace::BottomRight;
                        had_changes = true;
                        continue;
                    }
                    // Top right:
                    if let (None, None) = (
                        self.get_trace(Position::new(pos.x + 1, pos.y)),
                        self.get_trace(Position::new(pos.x, pos.y - 1)),
                    ) {
                        *trace = Trace::BottomLeft;
                        had_changes = true;
                        continue;
                    }
                    // Bottom Right:
                    if let (None, None) = (
                        self.get_trace(Position::new(pos.x - 1, pos.y)),
                        self.get_trace(Position::new(pos.x, pos.y + 1)),
                    ) {
                        *trace = Trace::TopRight;
                        had_changes = true;
                        continue;
                    }
                    // Bottom Left:
                    if let (None, None) = (
                        self.get_trace(Position::new(pos.x + 1, pos.y)),
                        self.get_trace(Position::new(pos.x, pos.y + 1)),
                    ) {
                        *trace = Trace::TopLeft;
                        had_changes = true;
                        continue;
                    }
                }

                // Check neighbors.
                let has_left = match self.get_trace(Position::new(pos.x - 1, pos.y)) {
                    Some(trace) => trace.points_right(),
                    None => Some(false),
                };
                let has_right = match self.get_trace(Position::new(pos.x + 1, pos.y)) {
                    Some(trace) => trace.points_left(),
                    None => Some(false),
                };
                let has_top = match self.get_trace(Position::new(pos.x, pos.y - 1)) {
                    Some(trace) => trace.points_down(),
                    None => Some(false),
                };
                let has_bottom = match self.get_trace(Position::new(pos.x, pos.y + 1)) {
                    Some(trace) => trace.points_up(),
                    None => Some(false),
                };
                match (has_left, has_right, has_top, has_bottom) {
                    (Some(true), Some(true), _, _) => {
                        *trace = Trace::LeftRight;
                        had_changes = true;
                    }
                    (Some(true), _, Some(true), _) => {
                        *trace = Trace::TopLeft;
                        had_changes = true;
                    }
                    (Some(true), _, _, Some(true)) => {
                        *trace = Trace::BottomLeft;
                        had_changes = true;
                    }
                    (_, Some(true), Some(true), _) => {
                        *trace = Trace::TopRight;
                        had_changes = true;
                    }
                    (_, Some(true), _, Some(true)) => {
                        *trace = Trace::BottomRight;
                        had_changes = true;
                    }
                    (_, _, Some(true), Some(true)) => {
                        *trace = Trace::TopBottom;
                        had_changes = true;
                    }
                    (Some(false), Some(false), _, _) => {
                        *trace = Trace::TopBottom;
                        had_changes = true;
                    }
                    (Some(false), _, Some(false), _) => {
                        *trace = Trace::BottomRight;
                        had_changes = true;
                    }
                    (Some(false), _, _, Some(false)) => {
                        *trace = Trace::TopRight;
                        had_changes = true;
                    }
                    (_, Some(false), Some(false), _) => {
                        *trace = Trace::BottomLeft;
                        had_changes = true;
                    }
                    (_, Some(false), _, Some(false)) => {
                        *trace = Trace::TopLeft;
                        had_changes = true;
                    }
                    (_, _, Some(false), Some(false)) => {
                        *trace = Trace::LeftRight;
                        had_changes = true;
                    }
                    (_, _, _, _) => {}
                }
            }

            self.traces = traces;
            log::debug!("{}", self.print()?);
        }

        Ok(())
    }

    #[allow(unused)]
    fn guess(&mut self) -> Result<()> {
        let traces = self.traces.clone();
        for (pos, trace) in traces.iter() {
            if *trace != Trace::Unknown {
                continue;
            }

            for option in Trace::options() {
                self.traces.insert(*pos, *option);
                if self.is_okay(*pos) {
                    log::debug!("{}", self.print()?);
                    if self.guess().is_ok() {
                        if !self.is_okay(*pos) {
                            panic!("Guess invalidated board!");
                        }
                        return Ok(());
                    }
                } else {
                    self.traces.insert(*pos, Trace::Unknown);
                }
            }

            self.traces.insert(*pos, Trace::Unknown);
            bail!("Nothing worked.");
        }

        // Check if loop is closed.
        let goal_visits: usize = self.traces.iter().fold(0, |acc, (_pos, t)| {
            acc + if *t != Trace::Obstruction { 1 } else { 0 }
        });
        log::debug!("Checking loop: goal={}", goal_visits);
        let mut total_visits = 0;
        let mut start_pos = Position::new(1, 1);
        let mut last_delta = Position::new(0, 0);
        let mut cursor_pos = start_pos.clone();
        loop {
            let trace = self.get_trace(cursor_pos).unwrap();
            if trace.points_right().unwrap() && last_delta.x != -1 {
                cursor_pos.x += 1;
                last_delta = Position::new(1, 0);
            } else if trace.points_down().unwrap() && last_delta.y != -1 {
                cursor_pos.y += 1;
                last_delta = Position::new(0, 1);
            } else if trace.points_left().unwrap() && last_delta.x != 1 {
                cursor_pos.x -= 1;
                last_delta = Position::new(-1, 0);
            } else if trace.points_up().unwrap() && last_delta.y != 1 {
                cursor_pos.y -= 1;
                last_delta = Position::new(0, -1);
            } else {
                start_pos.x += 1;
                cursor_pos.x += 1;
                continue;
            }

            total_visits += 1;

            if self.get_trace(cursor_pos).is_none() {
                bail!("Pushed out.");
            }
            if cursor_pos == start_pos {
                if total_visits < goal_visits {
                    bail!("Valid, but loops.");
                }
                return Ok(());
            }
        }
    }

    fn neighbors_okay(&self, pos: Position) -> bool {
        for i in [-1, 1] {
            let npos = Position::new(pos.x + i, pos.y);
            if let Some(trace) = self.get_trace(npos) {
                if trace == Trace::Unknown || trace == Trace::Obstruction {
                    continue;
                }
                if !self.is_okay(npos) {
                    return false;
                }
            }
        }
        for j in [-1, 1] {
            let npos = Position::new(pos.x, pos.y + j);
            if let Some(trace) = self.get_trace(npos) {
                if trace == Trace::Unknown || trace == Trace::Obstruction {
                    continue;
                }
                if !self.is_okay(npos) {
                    return false;
                }
            }
        }

        true
    }

    fn is_okay(&self, pos: Position) -> bool {
        let has_left = match self.get_trace(Position::new(pos.x - 1, pos.y)) {
            Some(trace) => trace.points_right(),
            None => Some(false),
        };
        let has_right = match self.get_trace(Position::new(pos.x + 1, pos.y)) {
            Some(trace) => trace.points_left(),
            None => Some(false),
        };
        let has_top = match self.get_trace(Position::new(pos.x, pos.y - 1)) {
            Some(trace) => trace.points_down(),
            None => Some(false),
        };
        let has_bottom = match self.get_trace(Position::new(pos.x, pos.y + 1)) {
            Some(trace) => trace.points_up(),
            None => Some(false),
        };

        let mut num_trues = 0usize;
        let mut num_falses = 0usize;
        for option in [has_left, has_right, has_top, has_bottom] {
            if let Some(o) = option {
                if o {
                    num_trues += 1;
                } else {
                    num_falses += 1;
                }
            }
        }

        if num_trues > 2 || num_falses > 2 {
            return false;
        }

        let trace = self.traces.get(&pos).unwrap();
        if let Some(true) = has_left {
            if !trace.points_left().unwrap() {
                return false;
            }
        } else if let Some(false) = has_left {
            if trace.points_left().unwrap() {
                return false;
            }
        }
        if let Some(true) = has_right {
            if !trace.points_right().unwrap() {
                return false;
            }
        } else if let Some(false) = has_right {
            if trace.points_right().unwrap() {
                return false;
            }
        }
        if let Some(true) = has_top {
            if !trace.points_up().unwrap() {
                return false;
            }
        } else if let Some(false) = has_top {
            if trace.points_up().unwrap() {
                return false;
            }
        }
        if let Some(true) = has_bottom {
            if !trace.points_down().unwrap() {
                return false;
            }
        } else if let Some(false) = has_bottom {
            if trace.points_down().unwrap() {
                return false;
            }
        }

        true
    }

    #[allow(unused)]
    fn guess_v2(&mut self) -> Result<()> {
        let goal_visits: usize = self.traces.iter().fold(0, |acc, (_pos, t)| {
            acc + if *t != Trace::Obstruction { 1 } else { 0 }
        });

        let mut start_pos = Position::new(1, 1);
        loop {
            match self.get_trace(start_pos).unwrap() {
                Trace::Obstruction => {
                    start_pos.x += 1;
                }
                Trace::Unknown => {
                    start_pos.x += 1;
                }
                _ => {
                    break;
                }
            }
        }

        log::info!("Starting guess_v2 @ {start_pos:?}");

        self.guess_v2_inner(
            start_pos,
            start_pos,
            goal_visits,
            1,
            Position::new(0, 0),
            true,
        )
    }

    fn guess_v2_inner(
        &mut self,
        start: Position,
        cursor: Position,
        max_depth: usize,
        depth: usize,
        last_dir: Position,
        check_visits: bool,
    ) -> Result<()> {
        log::info!("Depth {depth}/{max_depth}");
        if cursor == start && depth > 1 {
            if depth < max_depth {
                // log::error!("depth loop");
                bail!("Valid but loops");
            }
            log::info!("Complete!");
            return Ok(());
        }

        if check_visits {
            if let Some(true) = self.visits.get(&cursor) {
                // log::error!("visits loop\n{}", self.print()?);
                bail!("Valid but loops (visits)");
            }
        }

        let trace = self.get_trace(cursor);
        if trace.is_none() {
            bail!("Invalid position!");
        }
        let trace = trace.unwrap();

        self.visits.insert(cursor, true);

        if trace == Trace::Unknown {
            for option in Trace::options() {
                self.visits.insert(cursor, true);
                self.traces.insert(cursor, *option);
                if self.is_okay(cursor) && self.neighbors_okay(cursor) {
                    if self
                        .guess_v2_inner(start, cursor, max_depth, depth, last_dir, false)
                        .is_ok()
                    {
                        return Ok(());
                    }
                }
            }
            // log::error!("NONE");
            self.visits.insert(cursor, false);
            self.traces.insert(cursor, Trace::Unknown);
            bail!("No possible options");
        }

        let res = if trace.points_right().unwrap() && last_dir.x != -1 {
            self.guess_v2_inner(
                start,
                Position::new(cursor.x + 1, cursor.y),
                max_depth,
                depth + 1,
                Position::new(1, 0),
                true,
            )
        } else if trace.points_down().unwrap() && last_dir.y != -1 {
            self.guess_v2_inner(
                start,
                Position::new(cursor.x, cursor.y + 1),
                max_depth,
                depth + 1,
                Position::new(0, 1),
                true,
            )
        } else if trace.points_left().unwrap() && last_dir.x != 1 {
            self.guess_v2_inner(
                start,
                Position::new(cursor.x - 1, cursor.y),
                max_depth,
                depth + 1,
                Position::new(-1, 0),
                true,
            )
        } else if trace.points_up().unwrap() && last_dir.y != 1 {
            self.guess_v2_inner(
                start,
                Position::new(cursor.x, cursor.y - 1),
                max_depth,
                depth + 1,
                Position::new(0, -1),
                true,
            )
        } else {
            self.visits.insert(cursor, false);
            // log::error!("INVALID TRACE");
            bail!("Invalid trace!");
        };

        if res.is_err() {
            // log::error!("NO OPTIONS");
            self.visits.insert(cursor, false);
        }

        res
    }

    fn cost(&self) -> Result<usize> {
        Ok(self.traces.iter().fold(0, |acc, (pos, t)| {
            acc + ((1 + (pos.y - 1) as usize + (pos.x - 1) as usize * 1000) * t.factor())
        }))
    }

    fn print(&self) -> Result<String> {
        let mut out = String::new();

        for j in 1..(self.height + 1) {
            for i in 1..(self.width + 1) {
                out += match self.traces.get(&Position::new(i as i32, j as i32)) {
                    Some(trace) => trace.as_str(),
                    None => bail!("No trace as pos: {i},{j}"),
                }
            }
            out += "\n";
        }

        Ok(out)
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Trace {
    Obstruction,
    Unknown,
    TopBottom,
    LeftRight,
    BottomRight,
    BottomLeft,
    TopLeft,
    TopRight,
}

impl Trace {
    fn factor(&self) -> usize {
        match self {
            Self::Obstruction => 0,
            Self::Unknown => 0,
            Self::TopBottom => 2,
            Self::LeftRight => 3,
            Self::BottomRight => 5,
            Self::BottomLeft => 7,
            Self::TopRight => 11,
            Self::TopLeft => 13,
        }
    }
}

impl Trace {
    fn from_char(input: char) -> Result<Self> {
        Ok(match input {
            '#' => Self::Obstruction,
            '.' => Self::Unknown,
            '|' => Self::TopBottom,
            '-' => Self::LeftRight,
            'F' => Self::BottomRight,
            '7' => Self::BottomLeft,
            'L' => Self::TopRight,
            'J' => Self::TopLeft,
            _ => bail!("Invalid char: '{input}'"),
        })
    }

    fn as_str(&self) -> &'static str {
        match self {
            Self::Obstruction => "#",
            Self::Unknown => ".",
            Self::TopBottom => "|",
            Self::LeftRight => "-",
            Self::BottomRight => "F",
            Self::BottomLeft => "7",
            Self::TopRight => "L",
            Self::TopLeft => "J",
        }
    }

    fn options() -> &'static [Self] {
        &[
            Self::TopBottom,
            Self::LeftRight,
            Self::BottomRight,
            Self::BottomLeft,
            Self::TopRight,
            Self::TopLeft,
        ]
    }

    fn points_left(&self) -> Option<bool> {
        Some(match self {
            Self::Unknown => return None,
            Self::Obstruction => false,
            Self::LeftRight => true,
            Self::BottomLeft => true,
            Self::TopLeft => true,
            _ => false,
        })
    }

    fn points_up(&self) -> Option<bool> {
        Some(match self {
            Self::Unknown => return None,
            Self::Obstruction => false,
            Self::TopBottom => true,
            Self::TopRight => true,
            Self::TopLeft => true,
            _ => false,
        })
    }

    fn points_right(&self) -> Option<bool> {
        Some(match self {
            Self::Unknown => return None,
            Self::Obstruction => false,
            Self::LeftRight => true,
            Self::BottomRight => true,
            Self::TopRight => true,
            _ => false,
        })
    }

    fn points_down(&self) -> Option<bool> {
        Some(match self {
            Self::Unknown => return None,
            Self::Obstruction => false,
            Self::TopBottom => true,
            Self::BottomLeft => true,
            Self::BottomRight => true,
            _ => false,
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
