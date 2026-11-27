//! Simulation struct consisting of grid, rule and generation counter

use crate::cell::Cell;
use crate::grid::Grid;
use crate::rule::Rule;

/// A running automaton: the current grid, the rule driving it,
/// and how many generations have been computed so far.
pub struct Simulation<C: Cell, R: Rule<C>> {
    /// Current generation of cells.
    grid: Grid<C>,
    /// Rule applied to every cell on each step.
    rule: R,
    /// Number of steps performed; 0 for the initial grid.
    counter: usize,
}

impl<C: Cell, R: Rule<C>> Simulation<C, R> {
    /// Starts a simulation at generation 0.
    pub fn new(grid: Grid<C>, rule: R) -> Self {
        Self {
            grid,
            rule,
            counter: 0,
        }
    }

    /// Advances the simulation by one generation.
    pub fn step(&mut self) {
        self.grid = self.grid.step(&self.rule);
        self.counter += 1;
    }

    /// Current grid.
    pub fn grid(&self) -> &Grid<C> {
        &self.grid
    }

    /// Current grid, for changing cells by hand; the generation counter is kept.
    pub fn grid_mut(&mut self) -> &mut Grid<C> {
        &mut self.grid
    }

    /// Number of generations computed so far.
    pub fn generation(&self) -> usize {
        self.counter
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::EdgeMode;
    use crate::test_utils::{CopyFromLeft, grid};

    #[test]
    fn starts_at_generation_zero_with_given_grid() {
        let sim = Simulation::new(grid("#...", EdgeMode::Dead), CopyFromLeft);
        assert_eq!(sim.generation(), 0);
        assert_eq!(sim.grid().to_string(), "#...\n");
    }

    #[test]
    fn step_advances_grid_and_counter() {
        let mut sim = Simulation::new(grid("#...", EdgeMode::Dead), CopyFromLeft);
        sim.step();
        assert_eq!(sim.generation(), 1);
        assert_eq!(sim.grid().to_string(), ".#..\n");
        sim.step();
        assert_eq!(sim.generation(), 2);
        assert_eq!(sim.grid().to_string(), "..#.\n");
    }

    #[test]
    fn grid_mut_changes_grid_but_not_generation() {
        let mut sim = Simulation::new(grid("....", EdgeMode::Dead), CopyFromLeft);
        sim.grid_mut().toggle(2, 0).unwrap();
        assert_eq!(sim.grid().to_string(), "..#.\n");
        assert_eq!(sim.generation(), 0);
    }
}
