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

    /// The state after this one in `STATES`, wrapping around to the first;
    /// used to switch a cell's state by hand. A state missing from `STATES`
    /// becomes the first one, and with no `STATES` at all the default.
    fn toggled(&self) -> Self {
        let states = Self::STATES;
        let next = states
            .iter()
            .position(|state| state == self)
            .map_or(0, |i| (i + 1) % states.len());
        states.get(next).cloned().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::brians_brain::BrainCell;
    use crate::test_utils::Bit;

    #[test]
    fn toggled_switches_between_two_states() {
        assert_eq!(Bit::Off.toggled(), Bit::On);
        assert_eq!(Bit::On.toggled(), Bit::Off);
    }

    #[test]
    fn toggled_cycles_through_all_states_in_order() {
        assert_eq!(BrainCell::Off.toggled(), BrainCell::On);
        assert_eq!(BrainCell::On.toggled(), BrainCell::Dying);
        assert_eq!(BrainCell::Dying.toggled(), BrainCell::Off);
    }
}
