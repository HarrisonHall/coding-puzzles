//! Day 9.
//! Incorrect:
//! - 1167326
//! - 1482552
//! - 1082665

#![allow(unused)]

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut p = Points::try_from(input)?;
        let max = p.max_area_naive()?;
        log::info!("Max: {}", max);
        Ok(())
    }
    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut p = Points::try_from(input)?;
        p.finalize();
        let max = p.max_area_enclosed_colored()?;
        log::info!("Max: {}", max);
        Ok(())
    }
}

#[derive(Clone, Debug)]
struct Points {
    points: Vec<Point>,
    point_set: HashSet<Point>,
    all_colored: HashSet<Point>,
    perimeter_by_x: HashMap<u32, HashSet<u32>>,
    perimeter_by_y: HashMap<u32, HashSet<u32>>,
}

impl Points {
    /// Add point to points.
    fn add_point(&mut self, p: Point) {
        // Add colored points.
        self.all_colored.insert(p.clone());

        // Add perimeter.
        let mut last = None;
        if let Some(l) = self.points.last() {
            last = Some(l.clone());
        }
        if let Some(last) = last {
            if p.x == last.x {
                for y in p.y.min(last.y)..(p.y.max(last.y) + 1) {
                    let o = Point { x: p.x, y };
                    self.add_perimeter(&o);
                }
            }
            if p.y == last.y {
                for x in p.x.min(last.x)..(p.x.max(last.x) + 1) {
                    let o = Point { x, y: p.y };
                    self.add_perimeter(&o);
                }
            }
        }

        // Add point.
        self.points.push(p.clone());
        self.point_set.insert(p);
    }

    /// Add perimeter point.
    fn add_perimeter(&mut self, p: &Point) {
        self.all_colored.insert(p.clone());
        if let Some(set) = self.perimeter_by_x.get_mut(&p.x) {
            set.insert(p.y);
        } else {
            let mut set = HashSet::new();
            set.insert(p.y);
            self.perimeter_by_x.insert(p.x, set);
        }
        if let Some(set) = self.perimeter_by_y.get_mut(&p.y) {
            set.insert(p.x);
        } else {
            let mut set = HashSet::new();
            set.insert(p.x);
            self.perimeter_by_y.insert(p.y, set);
        }
    }

    /// Finalize points and perimeter.
    fn finalize(&mut self) {
        self.add_point(self.points[0].clone());
        // self.by_dist.sort_by(|(da, _), (db, _)| da.total_cmp(db));
    }

    fn point_in_range(&self, p: &Point, a: &Point, b: &Point) -> bool {
        let low_x = a.x.min(b.x);
        let high_x = a.x.max(b.x);
        let low_y = a.y.min(b.y);
        let high_y = a.y.max(b.y);
        // return ((p.x >= low_x && p.x <= high_x) && (p.y >= low_y && p.y <= high_y));
        return ((p.x > low_x && p.x < high_x) && (p.y > low_y && p.y < high_y));
    }

    fn max_area_naive(&self) -> Result<u64> {
        let mut max = 0u64;
        for a in &self.points {
            for b in &self.points {
                max = max.max(a.area(b));
            }
        }
        Ok(max)
    }

    fn max_area_enclosed_colored(&self) -> Result<u64> {
        let mut max = 0u64;
        let mut enclosed_set: HashMap<Point, bool> = HashMap::new();
        'f: for (i, a) in self.points.iter().enumerate() {
            log::info!("iter {}/{}", i + 1, self.points.len());
            for (j, b) in self.points.iter().enumerate() {
                if (j < i) {
                    continue;
                }
                let area = a.area(&b);
                // if !((a.x == 9 || b.x == 9) && (a.y == 3 || b.y == 3)) {
                //     continue;
                // }
                if area > max {
                    log::debug!("Eval: {:?} {:?} ({})", a, b, area);
                    if self.rect_is_enclosed2(&a, &b)? {
                        max = area;
                        log::info!("Max: {a:?} {b:?} ({area})");
                    }
                }
            }
        }

        Ok(max)
    }

    fn rect_is_enclosed2(&self, a: &Point, b: &Point) -> Result<bool> {
        // Check if other corners enclosed.
        if !self.point_is_enclosed2(&Point { x: a.x, y: b.y }) {
            log::debug!("Missing corner.");
            return Ok(false);
        }
        if !self.point_is_enclosed2(&Point { x: b.x, y: a.y }) {
            log::debug!("Missing corner.");
            return Ok(false);
        }

        // Check the rest of the perimter.
        for x in (a.x.min(b.x) + 1)..(a.x.max(b.x)) {
            if !self.point_is_enclosed2(&Point { x, y: a.y }) {
                return Ok(false);
            }
            if !self.point_is_enclosed2(&Point { x, y: b.y }) {
                return Ok(false);
            }
        }
        for y in (a.y.min(b.y) + 1)..(a.y.max(b.y)) {
            if !self.point_is_enclosed2(&Point { x: a.x, y }) {
                return Ok(false);
            }
            if !self.point_is_enclosed2(&Point { x: b.x, y }) {
                return Ok(false);
            }
        }

        Ok(true)
    }

    fn point_is_enclosed2(&self, p: &Point) -> bool {
        // If colored, it is enclosed.
        if self.all_colored.contains(p) {
            // log::info!("On perimeter! {p:?}");
            return true;
        }

        // Otherwise count all dirs.
        let mut west_per = 0u32;
        let mut west_points = 0u32;
        let mut east_per = 0u32;
        let mut east_points = 0u32;
        if let Some(xs) = self.perimeter_by_y.get(&p.y) {
            for x in xs.iter() {
                if *x == p.x {
                    panic!("UH OH");
                }
                if *x < p.x {
                    west_per += 1;
                    if self.point_set.contains(&Point { x: *x, y: p.y }) {
                        west_points += 1;
                    }
                } else {
                    east_per += 1;
                    if self.point_set.contains(&Point { x: *x, y: p.y }) {
                        east_points += 1;
                    }
                }
            }
        } else {
            return false;
        }

        log::debug!("p={p:?} East={east_per} West={west_per}");
        if west_points > 0 {
            if west_points % 2 != 0 {
                return false;
            }
        } else {
            if west_per % 2 == 0 {
                return false;
            }
        }
        if east_points > 0 {
            if east_points % 2 != 0 {
                return false;
            }
        } else {
            if east_per % 2 == 0 {
                return false;
            }
        }
        // if (west_per % 2 == 0 && !(west_points % 2 == 0)) || east_per % 2 == 0 {
        // if west_per % 2 == 0 || east_per % 2 == 0 {
        //     return false;
        // }

        let mut north_per = 0u32;
        let mut north_points = 0u32;
        let mut south_per = 0u32;
        let mut south_points = 0u32;
        if let Some(ys) = self.perimeter_by_x.get(&p.x) {
            for y in ys.iter() {
                if *y == p.y {
                    panic!("UH OH");
                }
                if *y < p.y {
                    north_per += 1;
                    if self.point_set.contains(&Point { x: p.x, y: *y }) {
                        north_points += 1;
                    }
                } else {
                    south_per += 1;
                    if self.point_set.contains(&Point { x: p.x, y: *y }) {
                        south_points += 1;
                    }
                }
            }
        } else {
            return false;
        }

        if north_points > 0 {
            if north_points % 2 != 0 {
                return false;
            }
        } else {
            if north_per % 2 == 0 {
                return false;
            }
        }
        if south_points > 0 {
            if south_points % 2 != 0 {
                return false;
            }
        } else {
            if south_per % 2 == 0 {
                return false;
            }
        }
        // if north_per % 2 == 0 || south_per % 2 == 0 {
        //     return false;
        // }

        true
    }
}

impl Default for Points {
    fn default() -> Self {
        Self {
            points: Vec::new(),
            all_colored: HashSet::new(),
            perimeter_by_x: HashMap::new(),
            perimeter_by_y: HashMap::new(),
            point_set: HashSet::new(),
        }
    }
}

impl TryFrom<&str> for Points {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut points = Self::default();

        for line in value.split("\n") {
            if line.len() == 0 {
                continue;
            }

            points.add_point(Point::try_from(line)?);
        }

        Ok(points)
    }
}

#[derive(Debug, Clone, Hash, Eq, PartialEq, Default)]
struct Point {
    x: u32,
    y: u32,
}

impl Point {
    fn area(&self, other: &Point) -> u64 {
        let w = (self.x.abs_diff(other.x) as u64) + 1;
        let h = (self.y.abs_diff(other.y) as u64) + 1;
        w * h
    }

    fn dist(&self) -> f32 {
        (self.x as f32 * self.x as f32) * (self.y as f32 * self.y as f32)
    }

    fn add(&self, x: i32, y: i32) -> Self {
        Self {
            x: (self.x as i64 + x as i64) as u32,
            y: (self.y as i64 + y as i64) as u32,
        }
    }
}

impl TryFrom<&str> for Point {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut coords = value.split(",");
        Ok(Self {
            x: coords.next().ok_or(anyhow!("X not number"))?.parse()?,
            y: coords.next().ok_or(anyhow!("Y not number"))?.parse()?,
        })
    }
}
