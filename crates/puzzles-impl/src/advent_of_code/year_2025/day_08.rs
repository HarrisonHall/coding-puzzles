//! Day 8.
//! Note: Solution is _slow_, could probably be sped up if I removed connections
//! from a set or something...

#![allow(unused)]

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut p = Junctions::try_from(input)?;
        let count = p.connect_and_count(1000)?;
        log::info!("Count: {}", count);
        Ok(())
    }
    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut p = Junctions::try_from(input)?;
        let count = p.connect_and_count_all()?;
        log::info!("Count: {}", count);
        Ok(())
    }
}

#[derive(Clone, Debug)]
struct Junctions {
    points: Vec<Point>,
    // closest: HashMap<Point, Point>,
}

impl Junctions {
    fn connect_and_count(&mut self, max: usize) -> Result<u64> {
        // All networks with counts.
        let mut networks = Vec::new();
        // Map of point to network idx.
        let mut point_to_network = HashMap::<Point, usize>::new();
        // Temp vec of points being added to network.
        let mut points_loc = Vec::<Point>::new();

        let mut direct_connections = HashSet::<(Point, Point)>::new();

        for i in 0..max {
            log::info!("Pair {i}");
            // Find closest dist.
            let mut closest_pair = (Point::default(), Point::default());
            let mut closest_dist: f32 = f32::MAX;
            for (i, a) in self.points.iter().enumerate() {
                for (j, b) in self.points.iter().enumerate() {
                    if j <= i {
                        continue;
                    }
                    if direct_connections.contains(&(a.clone(), b.clone())) {
                        log::debug!("Already directly connected!");
                        continue;
                    }
                    let dist = a.dist(b);
                    if dist < closest_dist {
                        closest_dist = dist;
                        closest_pair = (a.clone(), b.clone());
                    }
                }
            }

            let p = closest_pair.0.clone();
            let np = closest_pair.1.clone();

            // Connect.
            direct_connections.insert((p.clone(), np.clone()));
            direct_connections.insert((np.clone(), p.clone()));

            // Add to network.
            let nid1 = match point_to_network.get(&closest_pair.0) {
                Some(nid) => Some(*nid),
                None => None,
            };
            let nid2 = match point_to_network.get(&closest_pair.1) {
                Some(nid) => Some(*nid),
                None => None,
            };
            log::debug!("Connecting {p:?} ({nid1:?}) -> {np:?} ({nid2:?})");
            match (nid1, nid2) {
                (Some(nid1), Some(nid2)) => {
                    if nid1 != nid2 {
                        log::debug!("Merging {nid1} {nid2}");
                        networks[nid1] += networks[nid2];
                        networks[nid2] = 0;
                        for (p, nid) in point_to_network.iter_mut() {
                            if *nid == nid2 {
                                *nid = nid1;
                            }
                        }
                    } else {
                        log::debug!("Already connected");
                    }
                }
                (Some(nid1), None) => {
                    point_to_network.insert(np.clone(), nid1);
                    networks[nid1] += 1;
                }
                (None, Some(nid2)) => {
                    point_to_network.insert(p.clone(), nid2);
                    networks[nid2] += 1;
                }
                (None, None) => {
                    networks.push(2);
                    point_to_network.insert(p.clone(), networks.len() - 1);
                    point_to_network.insert(np.clone(), networks.len() - 1);
                }
            }
        }

        log::info!("Network: {:?}", &networks);

        // Count.
        let mut count = 1u64;
        networks.sort();
        for (i, size) in networks.iter().rev().enumerate() {
            if i > 2 {
                break;
            }
            log::debug!("Multiplying by next largest: {size}");
            count *= *size as u64;
        }
        Ok(count)
    }

    fn connect_and_count_all(&mut self) -> Result<u64> {
        // All networks with counts.
        let mut networks = Vec::new();
        // Map of point to network idx.
        let mut point_to_network = HashMap::<Point, usize>::new();
        // Temp vec of points being added to network.
        let mut points_loc = Vec::<Point>::new();

        let mut direct_connections = HashSet::<(Point, Point)>::new();

        let mut i = 0usize;
        let mut last_connection = (Point::default(), Point::default());
        'total: loop {
            log::info!("Iter {i}");

            // If all in same circuit, quit.
            for len in &networks {
                if *len == self.points.len() {
                    log::info!("All in same network!");
                    break 'total;
                }
            }

            // Find closest dist.
            let mut closest_pair = (Point::default(), Point::default());
            let mut closest_dist: f32 = f32::MAX;
            for (i, a) in self.points.iter().enumerate() {
                for (j, b) in self.points.iter().enumerate() {
                    if j <= i {
                        continue;
                    }
                    if direct_connections.contains(&(a.clone(), b.clone())) {
                        log::debug!("Already directly connected!");
                        continue;
                    }
                    let dist = a.dist(b);
                    if dist < closest_dist {
                        closest_dist = dist;
                        closest_pair = (a.clone(), b.clone());
                    }
                }
            }

            let p = closest_pair.0.clone();
            let np = closest_pair.1.clone();
            last_connection = (p.clone(), np.clone());

            // Connect.
            direct_connections.insert((p.clone(), np.clone()));
            direct_connections.insert((np.clone(), p.clone()));

            // Add to network.
            let nid1 = match point_to_network.get(&closest_pair.0) {
                Some(nid) => Some(*nid),
                None => None,
            };
            let nid2 = match point_to_network.get(&closest_pair.1) {
                Some(nid) => Some(*nid),
                None => None,
            };
            log::debug!("Connecting {p:?} ({nid1:?}) -> {np:?} ({nid2:?})");
            match (nid1, nid2) {
                (Some(nid1), Some(nid2)) => {
                    if nid1 != nid2 {
                        log::debug!("Merging {nid1} {nid2}");
                        networks[nid1] += networks[nid2];
                        networks[nid2] = 0;
                        for (p, nid) in point_to_network.iter_mut() {
                            if *nid == nid2 {
                                *nid = nid1;
                            }
                        }
                    } else {
                        log::debug!("Already connected");
                    }
                }
                (Some(nid1), None) => {
                    point_to_network.insert(np.clone(), nid1);
                    networks[nid1] += 1;
                }
                (None, Some(nid2)) => {
                    point_to_network.insert(p.clone(), nid2);
                    networks[nid2] += 1;
                }
                (None, None) => {
                    networks.push(2);
                    point_to_network.insert(p.clone(), networks.len() - 1);
                    point_to_network.insert(np.clone(), networks.len() - 1);
                }
            }

            i += 1;
        }

        log::info!("Network: {:?}", &networks);

        // Multiply.
        Ok(last_connection.0.x as u64 * last_connection.1.x as u64)
    }
}

impl Default for Junctions {
    fn default() -> Self {
        Self {
            points: Vec::new(),
            // closest: HashMap::new(),
        }
    }
}

impl TryFrom<&str> for Junctions {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut junctions = Junctions::default();

        for line in value.split("\n") {
            if line.len() == 0 {
                continue;
            }

            junctions.points.push(Point::try_from(line)?);
        }

        Ok(junctions)
    }
}

#[derive(Debug, Clone, Hash, Eq, PartialEq, Default)]
struct Point {
    x: u32,
    y: u32,
    z: u32,
}

impl Point {
    fn dist(&self, other: &Point) -> f32 {
        // (self.x.abs_diff(other.x) + self.y.abs_diff(other.y) + self.z.abs_diff(other.z)) as u64
        // let x = self.x.abs_diff(other.x) as u64;
        // let y = self.y.abs_diff(other.y) as u64;
        // let z = self.z.abs_diff(other.z) as u64;
        // (x * x + y * y + z * z).isqrt()
        let x = self.x.abs_diff(other.x) as f32;
        let y = self.y.abs_diff(other.y) as f32;
        let z = self.z.abs_diff(other.z) as f32;
        (x * x + y * y + z * z).sqrt()
    }
}

impl TryFrom<&str> for Point {
    type Error = anyhow::Error;
    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut coords = value.split(",");
        Ok(Self {
            x: coords.next().ok_or(anyhow!("X not number"))?.parse()?,
            y: coords.next().ok_or(anyhow!("Y not number"))?.parse()?,
            z: coords.next().ok_or(anyhow!("Z not number"))?.parse()?,
        })
    }
}
