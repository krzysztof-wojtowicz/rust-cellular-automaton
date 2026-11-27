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
    use crate::rules::wireworld::WireCell;
    use crate::test_utils::{AnyNeighbourOn, Bit, CopyFromLeft, grid};
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    #[test]
    fn new_get_set_and_toggle() {
        let mut grid: Grid<Bit> = Grid::new(3, 2, EdgeMode::Dead).unwrap();
        assert_eq!(grid.to_string(), "...\n...\n");
        grid.set(2, 1, Bit::On).unwrap();
        grid.toggle(0, 0).unwrap();
        assert_eq!(grid.get(2, 1).unwrap(), &Bit::On);
        assert_eq!(grid.to_string(), "#..\n..#\n");
    }

    #[test]
    fn invalid_coordinates_and_sizes_are_errors() {
        let mut grid = grid("...\n...", EdgeMode::Dead);
        assert!(matches!(
            grid.get(3, 0),
            Err(Error::OutOfBounds { x: 3, y: 0, .. })
        ));
        assert!(matches!(
            grid.set(0, 2, Bit::On),
            Err(Error::OutOfBounds { .. })
        ));
        assert!(matches!(grid.toggle(5, 5), Err(Error::OutOfBounds { .. })));
        assert!(matches!(
            Grid::<Bit>::new(0, 5, EdgeMode::Dead),
            Err(Error::InvalidSize {
                width: 0,
                height: 5
            })
        ));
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
        // CRLF line endings are accepted as well.
        let grid: Grid<Bit> = Grid::from_text("#..\r\n..#\r\n", EdgeMode::Wrap).unwrap();
        assert_eq!(
            (grid.width(), grid.height(), grid.edge()),
            (3, 2, EdgeMode::Wrap)
        );
        assert_eq!(grid.to_string(), "#..\n..#\n");
    }

    #[test]
    fn from_text_errors() {
        let parse = |text: &str| Grid::<Bit>::from_text(text, EdgeMode::Dead);
        assert!(matches!(
            parse("...\n.x."),
            Err(Error::UnknownSymbol {
                symbol: 'x',
                line: 2,
                column: 2
            })
        ));
        // 'ż' is two bytes but one character: an unknown symbol, not a ragged row.
        assert!(matches!(
            parse("..\nż."),
            Err(Error::UnknownSymbol {
                symbol: 'ż',
                line: 2,
                column: 1
            })
        ));
        assert!(matches!(
            parse("...\n..\n..."),
            Err(Error::RaggedRows {
                line: 2,
                expected: 3,
                found: 2
            })
        ));
        assert!(matches!(parse(""), Err(Error::EmptyPattern)));
        assert!(matches!(parse("\n"), Err(Error::EmptyPattern)));
    }

    #[test]
    fn from_file_loads_samples_and_reports_io_errors() {
        let path = |name: &str| format!("{}/data/{name}", env!("CARGO_MANIFEST_DIR"));
        for name in ["life_blinker.txt", "life_glider.txt", "life_gosper_gun.txt"] {
            Grid::<LifeCell>::from_file(path(name), EdgeMode::Dead).unwrap();
        }
        for name in [
            "brain_block.txt",
            "brain_glider.txt",
            "brain_gliders.txt",
            "brain_chaos.txt",
        ] {
            Grid::<BrainCell>::from_file(path(name), EdgeMode::Dead).unwrap();
        }
        Grid::<AntCell>::from_file(path("ant_single.txt"), EdgeMode::Dead).unwrap();
        for name in [
            "wire_example.txt",
            "wire_diodes.txt",
            "wire_gates.txt",
            "wire_clock.txt",
        ] {
            Grid::<WireCell>::from_file(path(name), EdgeMode::Dead).unwrap();
        }
        assert!(matches!(
            Grid::<Bit>::from_file(path("missing.txt"), EdgeMode::Dead),
            Err(Error::Io(_))
        ));
    }

    #[test]
    fn paste_at_position() {
        // Dead cells are copied too; the pattern may touch the bottom-right corner.
        let mut target = grid("####\n####\n####", EdgeMode::Dead);
        target.paste(&grid("..\n.#", EdgeMode::Dead), 2, 1).unwrap();
        assert_eq!(target.to_string(), "####\n##..\n##.#\n");
    }

    #[test]
    fn paste_that_does_not_fit_leaves_grid_unchanged() {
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
            target.paste(&pattern, usize::MAX, 0),
            Err(Error::PatternDoesNotFit { .. })
        ));
        assert!(matches!(
            target.paste_centered(&grid("#####", EdgeMode::Dead)),
            Err(Error::PatternDoesNotFit { .. })
        ));
        assert_eq!(target, before);
    }

    #[test]
    fn paste_centered_rounds_towards_top_left() {
        let mut target = grid(".....\n.....\n.....", EdgeMode::Dead);
        target.paste_centered(&grid("##", EdgeMode::Dead)).unwrap();
        // Free space 3 columns x 2 rows: x = 3 / 2 = 1, y = 2 / 2 = 1.
        assert_eq!(target.to_string(), ".....\n.##..\n.....\n");
    }

    #[test]
    fn state_counts_include_missing_states() {
        let counts = grid("#..\n#..", EdgeMode::Dead).state_counts();
        assert_eq!(counts, [(&Bit::Off, 4), (&Bit::On, 2)]);
        let counts = grid("...", EdgeMode::Dead).state_counts();
        assert_eq!(counts, [(&Bit::Off, 3), (&Bit::On, 0)]);
    }

    #[test]
    fn random_is_reproducible_with_seed() {
        let random = |width, height, seed| {
            Grid::<Bit>::random(
                width,
                height,
                EdgeMode::Wrap,
                &mut StdRng::seed_from_u64(seed),
            )
        };
        let grid = random(20, 10, 7).unwrap();
        assert_eq!(
            (grid.width(), grid.height(), grid.edge()),
            (20, 10, EdgeMode::Wrap)
        );
        assert_eq!(grid, random(20, 10, 7).unwrap());
        assert_ne!(grid, random(20, 10, 8).unwrap());
        assert!(matches!(random(4, 0, 7), Err(Error::InvalidSize { .. })));
    }
}
