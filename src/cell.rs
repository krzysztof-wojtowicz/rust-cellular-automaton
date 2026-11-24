//! Cell trait describing state of one grid cell

use std::fmt::Debug;

/// State of a single automaton cell.
///
/// `Default` is the "empty" state: it is also used for every cell outside
/// the grid when the edge mode is `Dead`.
pub trait Cell: Clone + PartialEq + Default + Debug {
    /// Symbol used for this state in pattern files and when printing.
    fn to_char(&self) -> char;

    /// State for the given symbol, or `None` if the symbol is unknown.
    fn from_char(c: char) -> Option<Self>;
}
