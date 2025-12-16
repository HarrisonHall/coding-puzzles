//! Solution trait.

/// A day challenge solution.
pub trait PuzzleSolution {
    /// The part 1 solution.
    fn solution_part1(&self, input: &str) -> anyhow::Result<()> {
        anyhow::bail!("Unimplemented.");
    }

    /// The part 2 solution.
    fn solution_part2(&self, input: &str) -> anyhow::Result<()> {
        anyhow::bail!("Unimplemented.");
    }
}
