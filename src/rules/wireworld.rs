//! Rule implementing WireWorld https://en.wikipedia.org/wiki/Wireworld

use crate::cell::Cell;
use crate::neighbourhood::Neighbourhood;
use crate::rule::Rule;
use rand::{Rng, RngExt};
use ratatui::style::{Color, Style};

/// State of a WireWorld cell.
///
/// Symbols: `.` empty, `#` conductor, `@` electron head, `&` electron tail.
/// `Empty` is the default ("empty") state.
#[derive(Clone, PartialEq, Default, Debug)]
pub enum WireCell {
    /// No wire; never changes. Also used for cells outside the grid.
    #[default]
    Empty,
    /// Front of an electron; the only state counted by conductors.
    Head,
    /// Back of an electron; keeps the electron from moving backwards.
    Tail,
    /// Wire without an electron.
    Conductor,
}

impl Cell for WireCell {
    const STATES: &'static [Self] = &[
        WireCell::Empty,
        WireCell::Conductor,
        WireCell::Head,
        WireCell::Tail,
    ];

    fn to_char(&self) -> char {
        match self {
            WireCell::Empty => '.',
            WireCell::Head => '@',
            WireCell::Tail => '&',
            WireCell::Conductor => '#',
        }
    }

    fn from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(WireCell::Empty),
            '@' => Some(WireCell::Head),
            '&' => Some(WireCell::Tail),
            '#' => Some(WireCell::Conductor),
            _ => None,
        }
    }

    fn random<R: Rng>(rng: &mut R) -> Self {
        // 50% empty, 40% conductor, 5% head, 5% tail:
        // enough wire for electrons to travel, few electrons to start with.
        match rng.random_range(0..20) {
            0..=9 => WireCell::Empty,
            10..=17 => WireCell::Conductor,
            18 => WireCell::Head,
            _ => WireCell::Tail,
        }
    }

    fn style(&self) -> Style {
        match self {
            WireCell::Empty => Style::new().fg(Color::Black).bg(Color::Black),
            WireCell::Conductor => Style::new().fg(Color::Yellow).bg(Color::Yellow),
            WireCell::Head => Style::new().fg(Color::Blue).bg(Color::Blue),
            WireCell::Tail => Style::new().fg(Color::Red).bg(Color::Red),
        }
    }
}

/// WireWorld on the Moore neighbourhood.
///
/// `Empty` stays empty, `Head` becomes `Tail`, `Tail` becomes `Conductor`,
/// and `Conductor` becomes `Head` if exactly 1 or 2 neighbours are heads.
/// Neighbour order does not matter, only the `Head` count.
pub struct WireWorld {}

impl Rule<WireCell> for WireWorld {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, cell: &WireCell, neighbours: &[WireCell]) -> WireCell {
        match cell {
            WireCell::Empty => WireCell::Empty,
            WireCell::Head => WireCell::Tail,
            WireCell::Tail => WireCell::Conductor,
            WireCell::Conductor => {
                match neighbours.iter().filter(|n| **n == WireCell::Head).count() {
                    1 | 2 => WireCell::Head,
                    _ => WireCell::Conductor,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{EdgeMode, Grid};
    use WireCell::*;

    /// Next state of `cell` whose Moore neighbours are `heads` cells `Head`,
    /// then `tails` cells `Tail`, the rest `Conductor`.
    fn next(cell: WireCell, heads: usize, tails: usize) -> WireCell {
        let neighbours: Vec<WireCell> = (0..8)
            .map(|i| match i {
                i if i < heads => Head,
                i if i < heads + tails => Tail,
                _ => Conductor,
            })
            .collect();
        WireWorld {}.next_state(&cell, &neighbours)
    }

    #[test]
    fn transitions() {
        for heads in 0..=8 {
            let expected = if heads == 1 || heads == 2 {
                Head
            } else {
                Conductor
            };
            assert_eq!(next(Conductor, heads, 0), expected, "{heads} heads");
            assert_eq!(next(Head, heads, 0), Tail);
            assert_eq!(next(Tail, heads, 0), Conductor);
            assert_eq!(next(Empty, heads, 0), Empty);
        }
        // Tails are not counted as heads.
        assert_eq!(next(Conductor, 0, 2), Conductor);
        assert_eq!(next(Conductor, 1, 3), Head);
    }

    #[test]
    fn electron_moves_along_wire() {
        let grid: Grid<WireCell> = Grid::from_text("&@###", EdgeMode::Dead).unwrap();
        assert_eq!(grid.step(&WireWorld {}).to_string(), "#&@##\n");
    }

    #[test]
    fn symbols_round_trip() {
        assert_eq!(WireCell::default(), Empty);
        let symbols: String = WireCell::STATES.iter().map(Cell::to_char).collect();
        assert_eq!(symbols, ".#@&");
        for cell in WireCell::STATES {
            assert_eq!(WireCell::from_char(cell.to_char()).as_ref(), Some(cell));
        }
    }
}
