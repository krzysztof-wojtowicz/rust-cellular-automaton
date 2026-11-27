//! Generic grid of cells with configurable edge behaviour

use clap::ValueEnum;
use rand::Rng;
use std::fmt;
use std::path::Path;

use crate::cell::Cell;
use crate::error::{Error, Result};
use crate::rule::Rule;

/// What lies beyond the edges of the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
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

    /// Grid sized to the text: each line is a row, each character a cell.
    ///
    /// Lines and columns in errors are counted from 1.
    pub fn from_text(text: &str, edge: EdgeMode) -> Result<Self> {
        let rows: Vec<&str> = text.lines().collect();
        let width = rows.first().map_or(0, |row| row.chars().count());
        if width == 0 {
            return Err(Error::EmptyPattern);
        }
        let mut grid = Self::new(width, rows.len(), edge)?;
        for (y, row) in rows.iter().enumerate() {
            let found = row.chars().count();
            if found != width {
                return Err(Error::RaggedRows {
                    line: y + 1,
                    expected: width,
                    found,
                });
            }
            for (x, symbol) in row.chars().enumerate() {
                grid.cells[y * width + x] = C::from_char(symbol).ok_or(Error::UnknownSymbol {
                    symbol,
                    line: y + 1,
                    column: x + 1,
                })?;
            }
        }
        Ok(grid)
    }

    /// Grid read from a pattern file (see [`Grid::from_text`]).
    pub fn from_file(path: impl AsRef<Path>, edge: EdgeMode) -> Result<Self> {
        Self::from_text(&std::fs::read_to_string(path)?, edge)
    }

    /// Grid of the given size with every cell drawn by [`Cell::random`].
    ///
    /// The same seeded `rng` always gives the same grid.
    /// Fails with `InvalidSize` like [`Grid::new`].
    pub fn random<R: Rng>(
        width: usize,
        height: usize,
        edge: EdgeMode,
        rng: &mut R,
    ) -> Result<Self> {
        let mut grid = Self::new(width, height, edge)?;
        grid.cells.fill_with(|| C::random(rng));
        Ok(grid)
    }

    /// Copies `pattern` so that its top-left corner lands at `(x, y)`.
    ///
    /// Fails with `PatternDoesNotFit` (leaving the grid unchanged) if any part
    /// of the pattern would fall outside the grid.
    pub fn paste(&mut self, pattern: &Grid<C>, x: usize, y: usize) -> Result<()> {
        let fits =
            |pos: usize, len: usize, max: usize| pos.checked_add(len).is_some_and(|end| end <= max);
        if !fits(x, pattern.width, self.width) || !fits(y, pattern.height, self.height) {
            return Err(Error::PatternDoesNotFit {
                pattern_width: pattern.width,
                pattern_height: pattern.height,
                x,
                y,
                width: self.width,
                height: self.height,
            });
        }
        for (py, row) in pattern.cells.chunks(pattern.width).enumerate() {
            let start = (y + py) * self.width + x;
            self.cells[start..start + pattern.width].clone_from_slice(row);
        }
        Ok(())
    }

    /// Pastes `pattern` in the centre of the grid (rounding towards the top-left).
    pub fn paste_centered(&mut self, pattern: &Grid<C>) -> Result<()> {
        let x = self.width.saturating_sub(pattern.width) / 2;
        let y = self.height.saturating_sub(pattern.height) / 2;
        self.paste(pattern, x, y)
    }

    /// Rows of the grid from top to bottom, each from left to right.
    pub fn rows(&self) -> impl Iterator<Item = &[C]> {
        self.cells.chunks(self.width)
    }

    /// How many cells are in each state, for every state in `C::STATES` order
    /// (states with no cells included, with a count of 0).
    pub fn state_counts(&self) -> Vec<(&'static C, usize)> {
        C::STATES
            .iter()
            .map(|state| (state, self.cells.iter().filter(|c| *c == state).count()))
            .collect()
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

    /// Switches the cell at `(x, y)` to its next state (see `Cell::toggled`).
    pub fn toggle(&mut self, x: usize, y: usize) -> Result<()> {
        let i = self.index(x, y)?;
        self.cells[i] = self.cells[i].toggled();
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
        for row in self.rows() {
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
    use crate::rules::brians_brain::BrainCell;
    use crate::rules::game_of_life::LifeCell;
    use crate::rules::langtons_ant::AntCell;
    use crate::test_utils::{AnyNeighbourOn, Bit, CopyFromLeft, grid};
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    #[test]
    fn state_counts_counts_every_state() {
        let grid = grid("#..\n.#.", EdgeMode::Dead);
        assert_eq!(grid.state_counts(), [(&Bit::Off, 4), (&Bit::On, 2)]);
    }

    #[test]
    fn state_counts_includes_missing_states() {
        let grid = grid("...", EdgeMode::Dead);
        assert_eq!(grid.state_counts(), [(&Bit::Off, 3), (&Bit::On, 0)]);
    }

    #[test]
    fn new_fills_with_default() {
        let grid: Grid<Bit> = Grid::new(3, 2, EdgeMode::Dead).unwrap();
        assert_eq!((grid.width(), grid.height()), (3, 2));
        assert_eq!(grid.to_string(), "...\n...\n");
    }

    #[test]
    fn new_rejects_zero_size() {
        let result: Result<Grid<Bit>> = Grid::new(0, 5, EdgeMode::Dead);
        assert!(matches!(
            result,
            Err(Error::InvalidSize {
                width: 0,
                height: 5
            })
        ));
    }

    #[test]
    fn set_then_get() {
        let mut grid = grid("...\n...", EdgeMode::Dead);
        grid.set(2, 1, Bit::On).unwrap();
        assert_eq!(grid.get(2, 1).unwrap(), &Bit::On);
        assert_eq!(grid.get(1, 1).unwrap(), &Bit::Off);
    }

    #[test]
    fn get_out_of_bounds() {
        let grid = grid("...\n...", EdgeMode::Dead);
        assert!(matches!(
            grid.get(3, 0),
            Err(Error::OutOfBounds { x: 3, y: 0, .. })
        ));
        assert!(matches!(grid.get(0, 2), Err(Error::OutOfBounds { .. })));
    }

    #[test]
    fn toggle_switches_only_that_cell() {
        let mut grid = grid("...\n...", EdgeMode::Dead);
        grid.toggle(1, 1).unwrap();
        assert_eq!(grid.to_string(), "...\n.#.\n");
        grid.toggle(1, 1).unwrap();
        assert_eq!(grid.to_string(), "...\n...\n");
    }

    #[test]
    fn toggle_out_of_bounds() {
        let mut grid = grid("...", EdgeMode::Dead);
        assert!(matches!(grid.toggle(3, 0), Err(Error::OutOfBounds { .. })));
    }

    #[test]
    fn set_out_of_bounds() {
        let mut grid = grid("...\n...", EdgeMode::Dead);
        assert!(matches!(
            grid.set(5, 5, Bit::On),
            Err(Error::OutOfBounds { .. })
        ));
    }

    #[test]
    fn display_prints_one_line_per_row() {
        assert_eq!(grid("#..\n..#", EdgeMode::Dead).to_string(), "#..\n..#\n");
    }

    #[test]
    fn rows_go_top_to_bottom_left_to_right() {
        let g = grid("#..\n..#", EdgeMode::Dead);
        let rows: Vec<&[Bit]> = g.rows().collect();
        assert_eq!(
            rows,
            [[Bit::On, Bit::Off, Bit::Off], [Bit::Off, Bit::Off, Bit::On]]
        );
    }

    #[test]
    fn dead_edges_do_not_wrap() {
        let next = grid("#..\n...\n...", EdgeMode::Dead).step(&AnyNeighbourOn);
        assert_eq!(next.to_string(), ".#.\n##.\n...\n");
    }

    #[test]
    fn wrap_edges_form_a_torus() {
        let next = grid("#...\n....\n....\n....", EdgeMode::Wrap).step(&AnyNeighbourOn);
        assert_eq!(next.to_string(), ".#.#\n##.#\n....\n##.#\n");
    }

    #[test]
    fn step_uses_only_previous_generation() {
        // Updating in place would smear the cell across the whole row.
        let next = grid("#...", EdgeMode::Dead).step(&CopyFromLeft);
        assert_eq!(next.to_string(), ".#..\n");
    }

    #[test]
    fn from_text_sizes_grid_to_text() {
        let grid: Grid<Bit> = Grid::from_text("#..\n..#\n", EdgeMode::Wrap).unwrap();
        assert_eq!(
            (grid.width(), grid.height(), grid.edge()),
            (3, 2, EdgeMode::Wrap)
        );
        assert_eq!(grid.to_string(), "#..\n..#\n");
    }

    #[test]
    fn from_text_accepts_crlf() {
        let grid: Grid<Bit> = Grid::from_text("#.\r\n.#\r\n", EdgeMode::Dead).unwrap();
        assert_eq!(grid.to_string(), "#.\n.#\n");
    }

    #[test]
    fn from_text_unknown_symbol() {
        let result: Result<Grid<Bit>> = Grid::from_text("...\n.x.", EdgeMode::Dead);
        assert!(matches!(
            result,
            Err(Error::UnknownSymbol {
                symbol: 'x',
                line: 2,
                column: 2
            })
        ));
    }

    #[test]
    fn from_text_ragged_rows() {
        let result: Result<Grid<Bit>> = Grid::from_text("...\n..\n...", EdgeMode::Dead);
        assert!(matches!(
            result,
            Err(Error::RaggedRows {
                line: 2,
                expected: 3,
                found: 2
            })
        ));
    }

    #[test]
    fn from_text_counts_characters_not_bytes() {
        // 'ż' is two bytes; it must be reported as an unknown symbol, not a ragged row.
        let result: Result<Grid<Bit>> = Grid::from_text("..\nż.", EdgeMode::Dead);
        assert!(matches!(
            result,
            Err(Error::UnknownSymbol {
                symbol: 'ż',
                line: 2,
                column: 1
            })
        ));
    }

    #[test]
    fn from_text_empty_pattern() {
        for text in ["", "\n", "\n\n"] {
            let result: Result<Grid<Bit>> = Grid::from_text(text, EdgeMode::Dead);
            assert!(matches!(result, Err(Error::EmptyPattern)), "{text:?}");
        }
    }

    #[test]
    fn from_file_missing_file_is_io_error() {
        let result: Result<Grid<Bit>> =
            Grid::from_file("/definitely/not/a/real/file", EdgeMode::Dead);
        assert!(matches!(result, Err(Error::Io(_))));
    }

    #[test]
    fn from_file_loads_every_sample_pattern() {
        let path = |name: &str| format!("{}/data/{name}", env!("CARGO_MANIFEST_DIR"));
        for name in ["life_blinker.txt", "life_glider.txt", "life_gosper_gun.txt"] {
            Grid::<LifeCell>::from_file(path(name), EdgeMode::Dead).unwrap();
        }
        let brain = Grid::<BrainCell>::from_file(path("brain_block.txt"), EdgeMode::Dead).unwrap();
        assert_eq!(brain.to_string(), "##\n##\n");
        let ant = Grid::<AntCell>::from_file(path("ant_single.txt"), EdgeMode::Dead).unwrap();
        assert_eq!(ant.get(0, 0).unwrap(), &AntCell::WhiteAntUp);
        let gun = Grid::<LifeCell>::from_file(path("life_gosper_gun.txt"), EdgeMode::Dead).unwrap();
        assert_eq!((gun.width(), gun.height()), (36, 9));
    }

    #[test]
    fn paste_at_position() {
        let mut target = grid("....\n....\n....", EdgeMode::Dead);
        target.paste(&grid("##\n.#", EdgeMode::Dead), 1, 1).unwrap();
        assert_eq!(target.to_string(), "....\n.##.\n..#.\n");
    }

    #[test]
    fn paste_overwrites_with_dead_cells_too() {
        let mut target = grid("####\n####", EdgeMode::Dead);
        target.paste(&grid(".#", EdgeMode::Dead), 2, 1).unwrap();
        assert_eq!(target.to_string(), "####\n##.#\n");
    }

    #[test]
    fn paste_touching_bottom_right_corner() {
        let mut target = grid("...\n...", EdgeMode::Dead);
        target.paste(&grid("#", EdgeMode::Dead), 2, 1).unwrap();
        assert_eq!(target.to_string(), "...\n..#\n");
    }

    #[test]
    fn paste_does_not_fit() {
        let mut target = grid("....\n....", EdgeMode::Dead);
        let before = target.clone();
        let pattern = grid("##\n##", EdgeMode::Dead);
        assert!(matches!(
            target.paste(&pattern, 3, 0),
            Err(Error::PatternDoesNotFit {
                pattern_width: 2,
                pattern_height: 2,
                x: 3,
                y: 0,
                width: 4,
                height: 2
            })
        ));
        assert!(matches!(
            target.paste(&pattern, 0, 1),
            Err(Error::PatternDoesNotFit { .. })
        ));
        assert!(matches!(
            target.paste(&pattern, usize::MAX, 0),
            Err(Error::PatternDoesNotFit { .. })
        ));
        assert_eq!(target, before);
    }

    #[test]
    fn paste_centered_places_pattern_in_middle() {
        let mut target = grid(".....\n.....\n.....", EdgeMode::Dead);
        target.paste_centered(&grid("#", EdgeMode::Dead)).unwrap();
        assert_eq!(target.to_string(), ".....\n..#..\n.....\n");
    }

    #[test]
    fn paste_centered_rounds_towards_top_left() {
        let mut target = grid("....\n....", EdgeMode::Dead);
        target.paste_centered(&grid("#", EdgeMode::Dead)).unwrap();
        // Free space 3 columns x 1 row: x = 3 / 2 = 1, y = 1 / 2 = 0.
        assert_eq!(target.to_string(), ".#..\n....\n");
    }

    #[test]
    fn paste_centered_pattern_larger_than_grid() {
        let mut target = grid("..\n..", EdgeMode::Dead);
        assert!(matches!(
            target.paste_centered(&grid("###", EdgeMode::Dead)),
            Err(Error::PatternDoesNotFit { .. })
        ));
    }

    #[test]
    fn step_keeps_size_and_edge() {
        let next = grid(".....\n.....", EdgeMode::Wrap).step(&CopyFromLeft);
        assert_eq!(
            (next.width(), next.height(), next.edge()),
            (5, 2, EdgeMode::Wrap)
        );
    }

    #[test]
    fn random_has_requested_size_and_edge() {
        let mut rng = StdRng::seed_from_u64(42);
        let grid: Grid<Bit> = Grid::random(7, 3, EdgeMode::Wrap, &mut rng).unwrap();
        assert_eq!(
            (grid.width(), grid.height(), grid.edge()),
            (7, 3, EdgeMode::Wrap)
        );
    }

    #[test]
    fn random_rejects_zero_size() {
        let mut rng = StdRng::seed_from_u64(42);
        let result: Result<Grid<Bit>> = Grid::random(4, 0, EdgeMode::Dead, &mut rng);
        assert!(matches!(
            result,
            Err(Error::InvalidSize {
                width: 4,
                height: 0
            })
        ));
    }

    #[test]
    fn random_same_seed_gives_same_grid() {
        let a: Grid<Bit> =
            Grid::random(20, 20, EdgeMode::Dead, &mut StdRng::seed_from_u64(7)).unwrap();
        let b: Grid<Bit> =
            Grid::random(20, 20, EdgeMode::Dead, &mut StdRng::seed_from_u64(7)).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn random_different_seeds_give_different_grids() {
        let a: Grid<Bit> =
            Grid::random(20, 20, EdgeMode::Dead, &mut StdRng::seed_from_u64(1)).unwrap();
        let b: Grid<Bit> =
            Grid::random(20, 20, EdgeMode::Dead, &mut StdRng::seed_from_u64(2)).unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn random_uses_cell_distribution() {
        // Bit::random is on with probability 30%; the grid must not be uniform.
        let mut rng = StdRng::seed_from_u64(42);
        let grid: Grid<Bit> = Grid::random(100, 100, EdgeMode::Dead, &mut rng).unwrap();
        let on = grid.to_string().chars().filter(|&c| c == '#').count();
        assert!((2_700..=3_300).contains(&on), "{on} cells on");
    }
}
