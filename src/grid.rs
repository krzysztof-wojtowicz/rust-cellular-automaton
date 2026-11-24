//! Generic grid of cells with configurable edge behaviour

use std::fmt;

use crate::cell::Cell;
use crate::error::{Error, Result};
use crate::rule::Rule;

/// What lies beyond the edges of the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EdgeMode {
    /// Cells outside the grid are `C::default()`.
    #[default]
    Dead,
    /// The grid wraps around in both directions (torus).
    Wrap,
}

/// Rectangular grid of cells, stored row by row.
///
/// `(x, y)` is column `x`, row `y`; `(0, 0)` is the top-left corner.
#[derive(Debug, Clone, PartialEq)]
pub struct Grid<C: Cell> {
    width: usize,
    height: usize,
    edge: EdgeMode,
    cells: Vec<C>,
}

impl<C: Cell> Grid<C> {
    /// Grid of the given size filled with `C::default()`.
    pub fn new(width: usize, height: usize, edge: EdgeMode) -> Result<Self> {
        if width == 0 || height == 0 {
            return Err(Error::InvalidSize { width, height });
        }
        Ok(Self {
            width,
            height,
            edge,
            cells: vec![C::default(); width * height],
        })
    }

    /// Number of columns.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Number of rows.
    pub fn height(&self) -> usize {
        self.height
    }

    /// Edge mode used when computing neighbours.
    pub fn edge(&self) -> EdgeMode {
        self.edge
    }

    /// Cell at `(x, y)`.
    pub fn get(&self, x: usize, y: usize) -> Result<&C> {
        let i = self.index(x, y)?;
        Ok(&self.cells[i])
    }

    /// Replaces the cell at `(x, y)`.
    pub fn set(&mut self, x: usize, y: usize, cell: C) -> Result<()> {
        let i = self.index(x, y)?;
        self.cells[i] = cell;
        Ok(())
    }

    /// Next generation, computed only from the current one.
    pub fn step<R: Rule<C>>(&self, rule: &R) -> Self {
        let offsets = rule.neighbourhood().neighbours();
        let mut neighbours = Vec::with_capacity(offsets.len());
        let cells = self
            .cells
            .iter()
            .enumerate()
            .map(|(i, cell)| {
                let (x, y) = (i % self.width, i / self.width);
                neighbours.clear();
                neighbours.extend(offsets.iter().map(|&offset| self.neighbour(x, y, offset)));
                rule.next_state(cell, &neighbours)
            })
            .collect();
        Self {
            width: self.width,
            height: self.height,
            edge: self.edge,
            cells,
        }
    }

    /// Index into `cells`, or `OutOfBounds`.
    fn index(&self, x: usize, y: usize) -> Result<usize> {
        if x < self.width && y < self.height {
            Ok(y * self.width + x)
        } else {
            Err(Error::OutOfBounds {
                x,
                y,
                width: self.width,
                height: self.height,
            })
        }
    }

    /// State of the cell at offset `(dx, dy)` from `(x, y)`, respecting the edge mode.
    fn neighbour(&self, x: usize, y: usize, (dx, dy): (isize, isize)) -> C {
        let position = match self.edge {
            EdgeMode::Dead => x.checked_add_signed(dx).zip(y.checked_add_signed(dy)),
            EdgeMode::Wrap => Some((wrap(x, dx, self.width), wrap(y, dy, self.height))),
        };
        position
            .and_then(|(nx, ny)| self.get(nx, ny).ok())
            .cloned()
            .unwrap_or_default()
    }
}

/// `value + delta` wrapped into `0..len`.
fn wrap(value: usize, delta: isize, len: usize) -> usize {
    (value as isize + delta).rem_euclid(len as isize) as usize
}

impl<C: Cell> fmt::Display for Grid<C> {
    /// One line of symbols per row.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.cells.chunks(self.width) {
            for cell in row {
                write!(f, "{}", cell.to_char())?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::neighbourhood::Neighbourhood;

    #[derive(Debug, Clone, PartialEq, Default)]
    enum Bit {
        #[default]
        Off,
        On,
    }

    impl Cell for Bit {
        fn to_char(&self) -> char {
            match self {
                Bit::Off => '.',
                Bit::On => '#',
            }
        }

        fn from_char(c: char) -> Option<Self> {
            match c {
                '.' => Some(Bit::Off),
                '#' => Some(Bit::On),
                _ => None,
            }
        }
    }

    /// Turns on if any Moore neighbour is on.
    struct AnyNeighbourOn;

    impl Rule<Bit> for AnyNeighbourOn {
        fn neighbourhood(&self) -> Neighbourhood {
            Neighbourhood::Moore
        }

        fn next_state(&self, _cell: &Bit, neighbours: &[Bit]) -> Bit {
            if neighbours.contains(&Bit::On) { Bit::On } else { Bit::Off }
        }
    }

    /// Copies the state of the left neighbour (VonNeumann index 3).
    struct CopyFromLeft;

    impl Rule<Bit> for CopyFromLeft {
        fn neighbourhood(&self) -> Neighbourhood {
            Neighbourhood::VonNeumann
        }

        fn next_state(&self, _cell: &Bit, neighbours: &[Bit]) -> Bit {
            neighbours.get(3).cloned().unwrap_or_default()
        }
    }

    fn grid_with_on(width: usize, height: usize, edge: EdgeMode, on: &[(usize, usize)]) -> Grid<Bit> {
        let mut grid = Grid::new(width, height, edge).unwrap();
        for &(x, y) in on {
            grid.set(x, y, Bit::On).unwrap();
        }
        grid
    }

    #[test]
    fn new_fills_with_default() {
        let grid: Grid<Bit> = Grid::new(3, 2, EdgeMode::Dead).unwrap();
        assert_eq!((grid.width(), grid.height()), (3, 2));
        assert_eq!(grid.get(2, 1).unwrap(), &Bit::Off);
    }

    #[test]
    fn new_rejects_zero_size() {
        let result: Result<Grid<Bit>> = Grid::new(0, 5, EdgeMode::Dead);
        assert!(matches!(result, Err(Error::InvalidSize { width: 0, height: 5 })));
    }

    #[test]
    fn set_then_get() {
        let grid = grid_with_on(3, 3, EdgeMode::Dead, &[(2, 1)]);
        assert_eq!(grid.get(2, 1).unwrap(), &Bit::On);
        assert_eq!(grid.get(1, 2).unwrap(), &Bit::Off);
    }

    #[test]
    fn get_out_of_bounds() {
        let grid: Grid<Bit> = Grid::new(3, 2, EdgeMode::Dead).unwrap();
        assert!(matches!(grid.get(3, 0), Err(Error::OutOfBounds { x: 3, y: 0, .. })));
        assert!(matches!(grid.get(0, 2), Err(Error::OutOfBounds { .. })));
    }

    #[test]
    fn set_out_of_bounds() {
        let mut grid: Grid<Bit> = Grid::new(3, 2, EdgeMode::Dead).unwrap();
        assert!(matches!(grid.set(5, 5, Bit::On), Err(Error::OutOfBounds { .. })));
    }

    #[test]
    fn display_prints_one_line_per_row() {
        let grid = grid_with_on(3, 2, EdgeMode::Dead, &[(0, 0), (2, 1)]);
        assert_eq!(grid.to_string(), "#..\n..#\n");
    }

    #[test]
    fn dead_edges_do_not_wrap() {
        let next = grid_with_on(3, 3, EdgeMode::Dead, &[(0, 0)]).step(&AnyNeighbourOn);
        assert_eq!(next.to_string(), ".#.\n##.\n...\n");
    }

    #[test]
    fn wrap_edges_form_a_torus() {
        let next = grid_with_on(4, 4, EdgeMode::Wrap, &[(0, 0)]).step(&AnyNeighbourOn);
        assert_eq!(next.to_string(), ".#.#\n##.#\n....\n##.#\n");
    }

    #[test]
    fn step_uses_only_previous_generation() {
        // Updating in place would smear the cell across the whole row.
        let next = grid_with_on(4, 1, EdgeMode::Dead, &[(0, 0)]).step(&CopyFromLeft);
        assert_eq!(next.to_string(), ".#..\n");
    }

    #[test]
    fn step_keeps_size_and_edge() {
        let next = grid_with_on(5, 2, EdgeMode::Wrap, &[]).step(&CopyFromLeft);
        assert_eq!((next.width(), next.height(), next.edge()), (5, 2, EdgeMode::Wrap));
    }
}
