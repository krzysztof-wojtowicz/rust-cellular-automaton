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
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    /// Eight Moore neighbours: `heads` cells `Head`, then `tails` cells `Tail`, rest `Conductor`.
    fn neighbours(heads: usize, tails: usize) -> Vec<WireCell> {
        (0..8)
            .map(|i| match i {
                i if i < heads => WireCell::Head,
                i if i < heads + tails => WireCell::Tail,
                _ => WireCell::Conductor,
            })
            .collect()
    }

    fn next(cell: WireCell, heads: usize, tails: usize) -> WireCell {
        WireWorld {}.next_state(&cell, &neighbours(heads, tails))
    }

    fn wire_grid(text: &str, edge: EdgeMode) -> Grid<WireCell> {
        Grid::from_text(text, edge).unwrap()
    }

    #[test]
    fn uses_moore_neighbourhood() {
        assert_eq!(WireWorld {}.neighbourhood(), Neighbourhood::Moore);
    }

    #[test]
    fn conductor_becomes_head_with_one_or_two_head_neighbours() {
        for heads in 0..=8 {
            let expected = if heads == 1 || heads == 2 {
                WireCell::Head
            } else {
                WireCell::Conductor
            };
            assert_eq!(
                next(WireCell::Conductor, heads, 0),
                expected,
                "{heads} heads"
            );
        }
    }

    #[test]
    fn tail_neighbours_are_not_counted_as_heads() {
        assert_eq!(next(WireCell::Conductor, 0, 2), WireCell::Conductor);
        assert_eq!(next(WireCell::Conductor, 1, 3), WireCell::Head);
        assert_eq!(next(WireCell::Conductor, 3, 1), WireCell::Conductor);
    }

    #[test]
    fn head_always_becomes_tail() {
        for heads in 0..=8 {
            assert_eq!(
                next(WireCell::Head, heads, 0),
                WireCell::Tail,
                "{heads} heads"
            );
        }
    }

    #[test]
    fn tail_always_becomes_conductor() {
        for heads in 0..=8 {
            assert_eq!(
                next(WireCell::Tail, heads, 0),
                WireCell::Conductor,
                "{heads} heads"
            );
        }
    }

    #[test]
    fn empty_always_stays_empty() {
        for heads in 0..=8 {
            assert_eq!(
                next(WireCell::Empty, heads, 0),
                WireCell::Empty,
                "{heads} heads"
            );
        }
    }

    #[test]
    fn neighbour_order_does_not_matter() {
        let mut n = neighbours(2, 1);
        n.reverse();
        assert_eq!(
            WireWorld {}.next_state(&WireCell::Conductor, &n),
            WireCell::Head
        );
    }

    #[test]
    fn electron_moves_along_wire() {
        let grid = wire_grid("&@###", EdgeMode::Dead);
        let grid = grid.step(&WireWorld {});
        assert_eq!(grid.to_string(), "#&@##\n");
        let grid = grid.step(&WireWorld {});
        assert_eq!(grid.to_string(), "##&@#\n");
    }

    #[test]
    fn electron_leaves_wire_end_in_dead_mode() {
        let grid = wire_grid("#&@", EdgeMode::Dead);
        let grid = grid.step(&WireWorld {}).step(&WireWorld {});
        assert_eq!(grid.to_string(), "###\n");
    }

    #[test]
    fn electron_wraps_around_in_wrap_mode() {
        // Empty rows above and below: with height 1 the wrapped rows above and
        // below would be the wire itself, so the head would be counted 3 times.
        let grid = wire_grid("...\n#&@\n...", EdgeMode::Wrap);
        let grid = grid.step(&WireWorld {});
        assert_eq!(grid.to_string(), "...\n@#&\n...\n");
    }

    #[test]
    fn electron_does_not_cross_empty_gap() {
        let grid = wire_grid("&@.##", EdgeMode::Dead);
        let grid = grid.step(&WireWorld {});
        assert_eq!(grid.to_string(), "#&.##\n");
    }

    #[test]
    fn example_pattern_parses_and_steps() {
        let text = include_str!("../../data/wire_example.txt");
        let grid = wire_grid(text, EdgeMode::Dead);
        assert_eq!((grid.width(), grid.height()), (26, 11));
        let next = grid.step(&WireWorld {});
        assert_ne!(next.to_string(), grid.to_string());
    }

    #[test]
    fn each_state_has_its_own_background() {
        assert_eq!(WireCell::Empty.style().bg, Some(Color::Black));
        assert_eq!(WireCell::Conductor.style().bg, Some(Color::Yellow));
        assert_eq!(WireCell::Head.style().bg, Some(Color::Blue));
        assert_eq!(WireCell::Tail.style().bg, Some(Color::Red));
    }

    #[test]
    fn default_is_empty() {
        assert_eq!(WireCell::default(), WireCell::Empty);
    }

    #[test]
    fn chars_round_trip() {
        for cell in [
            WireCell::Empty,
            WireCell::Head,
            WireCell::Tail,
            WireCell::Conductor,
        ] {
            assert_eq!(WireCell::from_char(cell.to_char()), Some(cell));
        }
        assert_eq!(WireCell::Empty.to_char(), '.');
        assert_eq!(WireCell::Head.to_char(), '@');
        assert_eq!(WireCell::Tail.to_char(), '&');
        assert_eq!(WireCell::Conductor.to_char(), '#');
    }

    #[test]
    fn unknown_char_is_rejected() {
        assert_eq!(WireCell::from_char('x'), None);
        assert_eq!(WireCell::from_char('o'), None);
    }

    /// Fraction of `n` seeded random cells for which `pred` holds.
    fn random_fraction(n: usize, pred: impl Fn(&WireCell) -> bool) -> f64 {
        let mut rng = StdRng::seed_from_u64(42);
        let hits = (0..n).filter(|_| pred(&WireCell::random(&mut rng))).count();
        hits as f64 / n as f64
    }

    #[test]
    fn random_follows_50_40_5_5_split() {
        let empty = random_fraction(10_000, |c| *c == WireCell::Empty);
        let conductor = random_fraction(10_000, |c| *c == WireCell::Conductor);
        let head = random_fraction(10_000, |c| *c == WireCell::Head);
        let tail = random_fraction(10_000, |c| *c == WireCell::Tail);
        assert!((0.47..=0.53).contains(&empty), "empty {empty}");
        assert!((0.37..=0.43).contains(&conductor), "conductor {conductor}");
        assert!((0.03..=0.07).contains(&head), "head {head}");
        assert!((0.03..=0.07).contains(&tail), "tail {tail}");
    }
}
