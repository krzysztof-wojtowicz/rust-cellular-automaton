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

    /// A cell turns on if its upper neighbour is on.
    struct CopyFromAbove;

    impl Rule<Bit> for CopyFromAbove {
        fn neighbourhood(&self) -> Neighbourhood {
            Neighbourhood::VonNeumann
        }

        fn next_state(&self, _cell: &Bit, neighbours: &[Bit]) -> Bit {
            neighbours[0].clone()
        }
    }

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
