//! Rule trait describing how cells change between generations

use crate::cell::Cell;
use crate::neighbourhood::Neighbourhood;

/// How a cell of type `C` evolves.
pub trait Rule<C: Cell> {
    /// Neighbourhood whose cells are passed to [`Rule::next_state`].
    fn neighbourhood(&self) -> Neighbourhood;

    /// Next state of `cell`, given the current states of its neighbours.
    ///
    /// `neighbours` is in exactly the order of
    /// [`Neighbourhood::neighbours`] for [`Rule::neighbourhood`]:
    /// `neighbours[i]` is the cell at offset `self.neighbourhood().neighbours()[i]`.
    /// Neighbours outside the grid are `C::default()` in `Dead` edge mode.
    fn next_state(&self, cell: &C, neighbours: &[C]) -> C;
}

#[cfg(test)]
mod tests {
    use crate::grid::EdgeMode;
    use crate::test_utils::{CopyFromAbove, CopyFromLeft, grid};

    /// `Grid::step` passes neighbours in the documented order:
    /// von Neumann index 0 is the upper neighbour, index 3 the left one.
    #[test]
    fn neighbours_are_passed_in_documented_order() {
        let start = grid("#.\n..", EdgeMode::Dead);
        assert_eq!(start.step(&CopyFromAbove).to_string(), "..\n#.\n");
        assert_eq!(start.step(&CopyFromLeft).to_string(), ".#\n..\n");
    }
}
