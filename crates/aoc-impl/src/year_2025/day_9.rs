//! Day 9.

#![allow(unused)]

use super::*;

pub struct Sol;

impl Solution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut p = Points::try_from(input)?;
        let max = p.max_area_naive()?;
        log::info!("Max: {}", max);
        Ok(())
    }
    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut p = Points::try_from(input)?;
        // let max = p.max_area_excluding()?;
        p.finalize();
        let max = p.max_area_enclosed()?;
        log::info!("Max: {}", max);
        // log::debug!("Dists: {:?}", &p.by_dist);
        Ok(())
    }
}

#[derive(Clone, Debug)]
struct Points {
    points: Vec<Point>,
    by_dist: Vec<(f32, Point)>,
    all_colored: HashSet<Point>,
    min_point: Point,
    max_point: Point,
    // x_to_y: HashMap<u32, u32>,
    // y_to_x: Vec<u32>,
    // by_x: HashMap<u32, Point>,
    // by_y: HashMap<u32, Point>,
}

impl Points {
    fn add_point(&mut self, p: Point) {
        // Insert by dist.
        // self.insert_by_dist(&p);
        self.by_dist.push((p.dist(), p.clone()));
        // Add colored points.
        self.all_colored.insert(p.clone());
        if let Some(last) = self.points.last() {
            if p.x == last.x {
                for y in p.y.min(last.y)..p.y.max(last.y) {
                    let o = Point { x: p.x, y };
                    self.all_colored.insert(o.clone());
                    self.by_dist.push((o.dist(), o.clone()));
                }
            }
            if p.y == last.y {
                for x in p.x.min(last.x)..p.x.max(last.x) {
                    let o = Point { x, y: p.y };
                    self.all_colored.insert(o.clone());
                    self.by_dist.push((o.dist(), o.clone()));
                }
            }
        }
        // Add point.
        self.points.push(p.clone());
        if self.points.len() == 1 {
            self.min_point = p.clone();
            self.max_point = p.clone();
        } else {
            self.min_point.x = self.min_point.x.min(p.x);
            self.min_point.y = self.min_point.y.min(p.y);
            self.max_point.x = self.max_point.x.max(p.x);
            self.max_point.y = self.max_point.y.max(p.y);
        }
    }

    fn finalize(&mut self) {
        let p = self.points[0].clone();
        if let Some(last) = self.points.last() {
            if p.x == last.x {
                for y in p.y.min(last.y)..p.y.max(last.y) {
                    let o = Point { x: p.x, y };
                    self.all_colored.insert(o.clone());
                    self.by_dist.push((o.dist(), o.clone()));
                }
            }
            if p.y == last.y {
                for x in p.x.min(last.x)..p.x.max(last.x) {
                    let o = Point { x, y: p.y };
                    self.all_colored.insert(o.clone());
                    self.by_dist.push((o.dist(), o.clone()));
                }
            }
        }
        self.by_dist.sort_by(|(da, _), (db, _)| da.total_cmp(db));
    }

    fn point_in_range(&self, p: &Point, a: &Point, b: &Point) -> bool {
        let low_x = a.x.min(b.x);
        let high_x = a.x.max(b.x);
        let low_y = a.y.min(b.y);
        let high_y = a.y.max(b.y);
        // return ((p.x >= low_x && p.x <= high_x) && (p.y >= low_y && p.y <= high_y));
        return ((p.x > low_x && p.x < high_x) && (p.y > low_y && p.y < high_y));
    }

    fn any_point_in_range(&self, a: &Point, b: &Point) -> bool {
        let low = Point {
            x: a.x.min(b.x),
            y: a.y.min(b.y),
        };
        let high = Point {
            x: a.x.max(b.x),
            y: a.y.max(b.y),
        };
        let low_dist = low.dist();
        let high_dist = high.dist();
        for (dist, p) in &self.by_dist {
            if *dist < low_dist {
                continue;
            }
            if *dist > high_dist {
                return false;
            }
            if *p == *a || *p == *b {
                continue;
            }
            if self.point_in_range(p, a, b) {
                log::debug!("Point in range: {p:?} in {a:?}-{b:?}");
                return true;
            }
        }

        false
    }

    fn is_colored(&mut self, p: &Point) -> bool {
        if p.x < self.min_point.x || p.x > self.max_point.x {
            return false;
        }
        if p.y < self.min_point.y || p.y > self.max_point.y {
            return false;
        }
        if self.all_colored.contains(p) {
            return true;
        }
        log::debug!("is_colored: {p:?}");
        if !self.is_colored_dir(p, -1, 0) {
            return false;
        }
        if !self.is_colored_dir(p, 1, 0) {
            return false;
        }
        if !self.is_colored_dir(p, 0, -1) {
            return false;
        }
        if !self.is_colored_dir(p, 0, 1) {
            return false;
        }
        // if self.is_colored(&p.add(-1, 0)) {
        //     self.all_colored.insert(p.add(-1, 0));
        //     return true;
        // }
        // if self.is_colored(&p.add(1, 0)) {
        //     self.all_colored.insert(p.add(1, 0));
        //     return true;
        // }
        // if self.is_colored(&p.add(0, 1)) {
        //     self.all_colored.insert(p.add(0, 1));
        //     return true;
        // }
        // if self.is_colored(&p.add(0, -1)) {
        //     self.all_colored.insert(p.add(0, -1));
        //     return true;
        // }

        true
    }

    fn is_colored_dir(&mut self, p: &Point, x: i32, y: i32) -> bool {
        let op = p;
        let mut p = op.clone();
        loop {
            if p.x < self.min_point.x || p.x > self.max_point.x {
                return false;
            }
            if p.y < self.min_point.y || p.y > self.max_point.y {
                return false;
            }
            if self.all_colored.contains(&p) {
                if x != 0 {
                    for x in op.x.min(p.x)..(op.x.max(p.x) + 1) {
                        self.all_colored.insert(Point { x, y: op.y });
                    }
                }
                if y != 0 {
                    for y in op.y.min(p.y)..(op.y.max(p.y) + 1) {
                        self.all_colored.insert(Point { x: op.x, y });
                    }
                }
                return true;
            }
            p.x = (p.x as i64 + x as i64) as u32;
            p.y = (p.y as i64 + y as i64) as u32;
        }

        false
    }

    fn is_colored_between(&mut self, a: &Point, b: &Point) -> bool {
        for x in a.x.min(b.x)..(a.x.max(b.x) + 1) {
            for y in a.y.min(b.y)..(a.y.max(b.y) + 1) {
                let p = Point { x, y };
                if !self.is_colored(&p) {
                    return false;
                }
            }
        }
        true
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

    fn max_area_colored(&mut self) -> Result<u64> {
        let mut max = 0u64;
        let points = self.points.clone();
        log::debug!("Min max {:?} {:?}", self.min_point, self.max_point);
        for (i, a) in points.iter().enumerate() {
            log::info!("{}/{}", i, points.len());
            for (j, b) in points.iter().enumerate() {
                if j <= i {
                    continue;
                }
                let area = a.area(b);
                if area > max {
                    if self.is_colored_between(a, b) {
                        max = max.max(a.area(b));
                    }
                }
            }
        }
        Ok(max)
    }

    fn max_area_excluding(&self) -> Result<u64> {
        // Find max.
        let mut max = 0u64;
        let mut max_combo = (Point::default(), Point::default());
        for (i, a) in self.points.iter().enumerate() {
            for (j, b) in self.points.iter().enumerate() {
                if j <= i {
                    continue;
                }
                let area = a.area(b);
                if area > max {
                    log::debug!("Checking new max: {area} ({a:?}-{b:?})");
                    if !self.any_point_in_range(a, b) {
                        max = area;
                        max_combo = (a.clone(), b.clone());
                    }
                }
            }
        }

        log::debug!("Max combo: {:?}-{:?}", max_combo.0, max_combo.1);

        Ok(max)
    }

    fn point_is_enclosed_from(&self, p: &Point, x: i32, y: i32) -> bool {
        if self.all_colored.contains(p) {
            log::debug!("Within: {p:?}");
            return true;
        }
        log::debug!("Check enclosed: {p:?} {x}, {y}");
        let dist = p.dist();
        let mut p = p.clone();
        let mut total = 0usize;
        for (d, other) in self.by_dist.iter() {
            if x < 0 || y < 0 {
                // if *d > dist {
                //     // break;
                //     continue;
                // }
                log::debug!("{d} < {dist} {other:?}");
                if x < 0 && other.x < p.x && other.y == p.y {
                    total += 1;
                    return true;
                }
                if y < 0 && other.y < p.y && other.x == p.x {
                    total += 1;
                    return true;
                }
            }
            if x > 0 || y > 0 {
                // if dist < *d {
                //     continue;
                // }
                if x > 0 && other.x > p.x && other.y == p.y {
                    total += 1;
                    return true;
                }
                if y > 0 && other.y > p.y && other.x == p.x {
                    total += 1;
                    return true;
                }
            }
        }

        // log::debug!("Total: {total}");

        false
        // return total % 2 == 1;
        // return total > 0;
    }

    fn point_is_enclosed(&self, p: &Point) -> bool {
        return (self.point_is_enclosed_from(p, -1, 0)
            && self.point_is_enclosed_from(p, 1, 0)
            && self.point_is_enclosed_from(p, 0, -1)
            && self.point_is_enclosed_from(p, 0, 1));
    }

    fn rect_is_enclosed(
        &self,
        enclosed_set: &mut HashMap<Point, bool>,
        p_min: &Point,
        p_max: &Point,
    ) -> bool {
        for x in p_min.x..(p_max.x + 1) {
            let p = Point { x, y: p_min.y };
            if let Some(enclosed) = enclosed_set.get(&p) {
                if !enclosed {
                    return false;
                }
            }
            if !self.point_is_enclosed_from(&p, 0, -1) {
                enclosed_set.insert(p, false);
                return false;
            }
            enclosed_set.insert(p, true);
            let p = Point { x, y: p_max.y };
            if let Some(enclosed) = enclosed_set.get(&p) {
                if !enclosed {
                    return false;
                }
            }
            if !self.point_is_enclosed_from(&p, 0, 1) {
                enclosed_set.insert(p, false);
                return false;
            }
            enclosed_set.insert(p, true);
        }
        for y in p_min.y..(p_max.y + 1) {
            let p = Point { x: p_min.x, y };
            if let Some(enclosed) = enclosed_set.get(&p) {
                if !enclosed {
                    return false;
                }
            }
            if !self.point_is_enclosed_from(&p, -1, 0) {
                enclosed_set.insert(p, false);
                return false;
            }
            enclosed_set.insert(p, true);
            let p = Point { x: p_max.x, y };
            if let Some(enclosed) = enclosed_set.get(&p) {
                if !enclosed {
                    return false;
                }
            }
            if !self.point_is_enclosed_from(&p, 1, 0) {
                enclosed_set.insert(p, false);
                return false;
            }
            enclosed_set.insert(p, true);
        }

        true
    }

    fn max_area_enclosed(&self) -> Result<u64> {
        let mut all_xs = HashSet::<u32>::new();
        let mut all_ys = HashSet::<u32>::new();
        for p in &self.points {
            all_xs.insert(p.x);
            all_ys.insert(p.y);
        }
        let mut all_xs: Vec<u32> = all_xs.into_iter().collect();
        all_xs.sort();
        let mut all_ys: Vec<u32> = all_ys.into_iter().collect();
        all_ys.sort();
        log::info!("Sorted inputs.");

        // let mut max = 0u64;
        // 'f: for (i1, x1) in all_xs.iter().enumerate() {
        //     let x1 = *x1;
        //     for (i2, x2) in all_xs.iter().enumerate() {
        //         if (i2 <= i1) {
        //             continue;
        //         }
        //         for (j1, y1) in all_ys.iter().enumerate() {
        //             let y1 = *y1;
        //             let x2 = *x2;
        //             for (j2, y2) in all_ys.iter().enumerate() {
        //                 if (j2 <= j1) {
        //                     continue;
        //                 }
        //                 let y2 = *y2;
        //                 let p1 = Point {
        //                     x: x1.min(x2),
        //                     y: y1.min(y2),
        //                 };
        //                 let p2 = Point {
        //                     x: x1.max(x2),
        //                     y: y1.max(y2),
        //                 };
        //                 let area = p1.area(&p2);
        //                 if area > max {
        //                     log::debug!("Eval: {:?} {:?}", p1, p2);
        //                     if self.rect_is_enclosed(&p1, &p2) {
        //                         max = area;
        //                         log::info!("Max: {p1:?} {p2:?}");
        //                     } else {
        //                         // break 'f;
        //                     }
        //                 }
        //             }
        //         }
        //     }
        // }
        let mut max = 0u64;
        let mut enclosed_set: HashMap<Point, bool> = HashMap::new();
        'f: for (i, a) in self.points.iter().enumerate() {
            log::info!("iter {i}/{}", self.points.len());
            for (j, b) in self.points.iter().rev().enumerate() {
                // if (i <= j) {
                //     continue;
                // }
                let p1 = Point {
                    x: a.x.min(b.x),
                    y: a.y.min(b.y),
                };
                let p2 = Point {
                    x: a.x.max(b.x),
                    y: a.y.max(b.y),
                };
                let area = p1.area(&p2);
                if area > max {
                    log::debug!("Eval: {:?} {:?}", p1, p2);
                    if self.rect_is_enclosed(&mut enclosed_set, &p1, &p2) {
                        max = area;
                        log::info!("Max: {p1:?} {p2:?} ({area})");
                    } else {
                        // break 'f;
                    }
                }
            }
        }

        Ok(max)
    }
}

impl Default for Points {
    fn default() -> Self {
        Self {
            points: Vec::new(),
            by_dist: Vec::new(),
            all_colored: HashSet::new(),
            min_point: Point::default(),
            max_point: Point::default(),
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
