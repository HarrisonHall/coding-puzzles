//! Day 11.

#![allow(unused)]

use super::*;

pub struct Sol;

impl PuzzleSolution for Sol {
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        let mut s = Servers::try_from(input)?;
        let total = s.total_unique_paths()?;
        log::info!("Total: {}", total);
        Ok(())
    }
    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        let mut s = Servers::try_from(input)?;
        let total = s.total_unique_paths_passing()?;
        log::info!("Total: {}", total);
        Ok(())
    }
}

#[derive(Clone, Debug)]
struct Servers {
    connections: HashMap<Server, HashSet<Server>>,
    dac: Server,
    fft: Server,
}

impl Servers {
    fn add_connection(&mut self, from: Server, to: Server) {
        if let Some(set) = self.connections.get_mut(&from) {
            set.insert(to);
        } else {
            let mut set = HashSet::new();
            set.insert(to);
            self.connections.insert(from, set);
        }
    }

    fn total_unique_paths(&self) -> Result<u32> {
        self.total_unique_paths_rec(&Server::new("you"), &Server::new("out"))
    }

    fn total_unique_paths_rec(&self, server: &Server, goal: &Server) -> Result<u32> {
        if server == goal {
            return Ok(1);
        }
        let mut total: u32 = 0;
        if let Some(set) = self.connections.get(server) {
            for other in set.iter() {
                total += self.total_unique_paths_rec(other, goal)?;
            }
        }
        Ok(total)
    }

    fn total_unique_paths_passing(&self) -> Result<u64> {
        let mut cache: HashMap<(Server, PassState), u64> = HashMap::new();
        self.total_unique_paths_passing_rec(
            &Server::new("svr"),
            &Server::new("out"),
            PassState::None,
            &mut cache,
        )
    }

    fn total_unique_paths_passing_rec(
        &self,
        server: &Server,
        goal: &Server,
        mut state: PassState,
        cache: &mut HashMap<(Server, PassState), u64>,
    ) -> Result<u64> {
        // log::debug!("{:?} {:?}", server, goal);
        if *server == self.dac {
            // log::debug!("Passed dac!");
            state = state.passed_dac();
        }
        if *server == self.fft {
            // log::debug!("Passed fft!");
            state = state.passed_fft();
        }

        if server == goal {
            if state == PassState::DacFft {
                return Ok(1);
            }
            return Ok(0);
        }

        let mut total: u64 = 0;
        if let Some(set) = self.connections.get(server) {
            for other in set.iter() {
                if let Some(t) = cache.get(&(other.clone(), state)) {
                    total += t;
                } else {
                    let t = self.total_unique_paths_passing_rec(other, goal, state, cache)?;
                    log::info!("Caching t: {t} ({other:?})");
                    cache.insert((other.clone(), state), t);
                    total += t;
                }
            }
        }

        Ok(total)
    }
}

impl Default for Servers {
    fn default() -> Self {
        Self {
            connections: HashMap::new(),
            dac: Server::new("dac"),
            fft: Server::new("fft"),
        }
    }
}

impl TryFrom<&str> for Servers {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut s = Self::default();

        for line in value.split("\n") {
            if line.len() == 0 {
                continue;
            }

            let mut servers = line.split(" ");
            let from = Server::try_from(servers.next().unwrap())?;

            while let Some(to) = servers.next() {
                s.add_connection(from.clone(), Server::new(to));
            }
        }

        Ok(s)
    }
}

#[derive(Debug, Clone, Hash, Eq, PartialEq, Default)]
struct Server(String);

impl Server {
    fn new(val: &str) -> Self {
        Self(val.into())
    }
}

impl TryFrom<&str> for Server {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        if value.ends_with(":") {
            return Ok(Self::new(&value[..value.len() - 1]));
        }
        Ok(Self::new(value))
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
enum PassState {
    None,
    Dac,
    Fft,
    DacFft,
}

impl PassState {
    fn passed_dac(&self) -> Self {
        match *self {
            Self::None => Self::Dac,
            Self::Dac => Self::Dac,
            Self::Fft => Self::DacFft,
            Self::DacFft => Self::DacFft,
        }
    }

    fn passed_fft(&self) -> Self {
        match *self {
            Self::None => Self::Fft,
            Self::Dac => Self::DacFft,
            Self::Fft => Self::Fft,
            Self::DacFft => Self::DacFft,
        }
    }
}
