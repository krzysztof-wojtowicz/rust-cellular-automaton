//! Cell trait describing state of one grid cell

use rand::Rng;
use ratatui::style::Style;
use std::fmt::Debug;

/// State of a single automaton cell.
///
/// `Default` is the "empty" state: it is also used for every cell outside
/// the grid when the edge mode is `Dead`.
pub trait Cell: Clone + PartialEq + Default + Debug + 'static {
    /// Every state, each exactly once, in the order they are listed to the user
    /// (e.g. in the cell distribution chart).
    const STATES: &'static [Self];

    /// Symbol used for this state in pattern files and when printing.
    fn to_char(&self) -> char;

    /// State for the given symbol, or `None` if the symbol is unknown.
    fn from_char(c: char) -> Option<Self>;

    /// Random state used to fill a grid when no pattern is given.
    ///
    /// The distribution is chosen by each automaton: a uniform choice over
    /// all states would, for example, put an ant on most cells of a
    /// Langton's ant grid. The generator is passed in so that tests (or a
    /// `--seed` option) can use a seeded one and get reproducible grids.
    fn random<R: Rng>(rng: &mut R) -> Self;

    /// Colours used to draw this state in the terminal: the background
    /// marks the state, the foreground keeps the symbol readable on it.
    ///
    /// Defined by each automaton so that colours live in the library,
    /// not in the application that draws the grid.
    fn style(&self) -> Style;
}
