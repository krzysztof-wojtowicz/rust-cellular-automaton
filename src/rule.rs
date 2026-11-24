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
    use super::*;
    use crate::test_utils::{Bit, CopyFromAbove};

    #[test]
    fn rule_reports_its_neighbourhood() {
        assert_eq!(CopyFromAbove.neighbourhood(), Neighbourhood::VonNeumann);
    }

    #[test]
    fn rule_uses_documented_neighbour_order() {
        // VonNeumann order: up, right, down, left.
        let neighbours = [Bit::On, Bit::Off, Bit::Off, Bit::Off];
        assert_eq!(CopyFromAbove.next_state(&Bit::Off, &neighbours), Bit::On);
    }
}
