//! Life-like rule configured at runtime with a B/S rule string

use std::fmt;
use std::str::FromStr;

use super::game_of_life::LifeCell;
use crate::error::{Error, Result};
use crate::neighbourhood::Neighbourhood;
use crate::rule::Rule;

/// Life-like rule on the Moore neighbourhood, given in B/S notation,
/// e.g. `B3/S23` (Life), `B36/S23` (HighLife) or `B2/S` (Seeds).
///
/// A dead cell with `n` alive neighbours is born if `n` is listed after `B`;
/// an alive cell with `n` alive neighbours survives if `n` is listed after `S`.
/// Every other cell is dead in the next generation. Neighbour order does not
/// matter, only the alive count. Uses the same cells as [`GameOfLife`](super::game_of_life::GameOfLife).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LifeLike {
    /// `birth[n]`: a dead cell with `n` alive neighbours becomes alive.
    birth: [bool; 9],
    /// `survive[n]`: an alive cell with `n` alive neighbours stays alive.
    survive: [bool; 9],
}

impl FromStr for LifeLike {
    type Err = Error;

    /// Parses `B<digits>/S<digits>` (letters in either case). Digits must be
    /// 0–8 and appear at most once in each part; either list may be empty.
    fn from_str(text: &str) -> Result<Self> {
        let invalid = || Error::InvalidRule(text.to_string());
        let (birth, survive) = text.split_once('/').ok_or_else(invalid)?;
        let birth = birth.strip_prefix(['B', 'b']).ok_or_else(invalid)?;
        let survive = survive.strip_prefix(['S', 's']).ok_or_else(invalid)?;
        Ok(Self {
            birth: parse_counts(birth).ok_or_else(invalid)?,
            survive: parse_counts(survive).ok_or_else(invalid)?,
        })
    }
}

/// Formats the rule in canonical B/S notation, e.g. `B36/S23`.
impl fmt::Display for LifeLike {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let digits = |counts: &[bool; 9]| -> String {
            (0..9)
                .filter(|&n| counts[n])
                .map(|n| n.to_string())
                .collect()
        };
        write!(f, "B{}/S{}", digits(&self.birth), digits(&self.survive))
    }
}

/// Neighbour counts listed in `digits`; `None` for a non-digit, a digit
/// above 8 or a repeated digit.
fn parse_counts(digits: &str) -> Option<[bool; 9]> {
    let mut counts = [false; 9];
    for c in digits.chars() {
        let n = c.to_digit(10).filter(|&n| n <= 8)? as usize;
        // duplicate
        if counts[n] {
            return None;
        }
        counts[n] = true;
    }
    Some(counts)
}

impl Rule<LifeCell> for LifeLike {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, cell: &LifeCell, neighbours: &[LifeCell]) -> LifeCell {
        let alive = neighbours.iter().filter(|n| **n == LifeCell::Alive).count();
        let counts = match cell {
            LifeCell::Alive => &self.survive,
            LifeCell::Dead => &self.birth,
        };
        match counts.get(alive) {
            Some(true) => LifeCell::Alive,
            _ => LifeCell::Dead,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::game_of_life::GameOfLife;

    /// Eight Moore neighbours, the first `alive` of which are alive.
    fn neighbours(alive: usize) -> Vec<LifeCell> {
        (0..8)
            .map(|i| {
                if i < alive {
                    LifeCell::Alive
                } else {
                    LifeCell::Dead
                }
            })
            .collect()
    }

    fn rule(text: &str) -> LifeLike {
        text.parse().unwrap()
    }

    /// Neighbour counts (0..=8) for which `cell` is alive in the next generation.
    fn alive_counts(rule: &LifeLike, cell: LifeCell) -> Vec<usize> {
        (0..=8)
            .filter(|&n| rule.next_state(&cell, &neighbours(n)) == LifeCell::Alive)
            .collect()
    }

    #[test]
    fn uses_moore_neighbourhood() {
        assert_eq!(rule("B3/S23").neighbourhood(), Neighbourhood::Moore);
    }

    #[test]
    fn b3_s23_matches_game_of_life() {
        let life_like = rule("B3/S23");
        for cell in [LifeCell::Dead, LifeCell::Alive] {
            for n in 0..=8 {
                assert_eq!(
                    life_like.next_state(&cell, &neighbours(n)),
                    GameOfLife {}.next_state(&cell, &neighbours(n)),
                    "{cell:?} with {n} neighbours"
                );
            }
        }
    }

    #[test]
    fn highlife_births_on_three_and_six() {
        let highlife = rule("B36/S23");
        assert_eq!(alive_counts(&highlife, LifeCell::Dead), [3, 6]);
        assert_eq!(alive_counts(&highlife, LifeCell::Alive), [2, 3]);
    }

    #[test]
    fn seeds_never_survives() {
        let seeds = rule("B2/S");
        assert_eq!(alive_counts(&seeds, LifeCell::Dead), [2]);
        assert!(alive_counts(&seeds, LifeCell::Alive).is_empty());
    }

    #[test]
    fn all_counts_and_lowercase_letters_are_accepted() {
        let all = rule("b012345678/s012345678");
        assert_eq!(
            alive_counts(&all, LifeCell::Dead),
            (0..=8).collect::<Vec<_>>()
        );
        assert_eq!(
            alive_counts(&all, LifeCell::Alive),
            (0..=8).collect::<Vec<_>>()
        );
    }

    #[test]
    fn empty_lists_are_accepted() {
        let nothing = rule("B/S");
        assert!(alive_counts(&nothing, LifeCell::Dead).is_empty());
        assert!(alive_counts(&nothing, LifeCell::Alive).is_empty());
    }

    #[test]
    fn neighbour_order_does_not_matter() {
        let mut n = neighbours(6);
        n.reverse();
        assert_eq!(
            rule("B36/S23").next_state(&LifeCell::Dead, &n),
            LifeCell::Alive
        );
    }

    #[test]
    fn invalid_strings_are_rejected() {
        for text in [
            "", "B3", "B3S23", "3/23", "B3/23", "S23/B3", "B9/S23", "B3/S2x", "B33/S23", "B3/S23/",
            " B3/S23", "B-1/S",
        ] {
            assert!(
                matches!(text.parse::<LifeLike>(), Err(Error::InvalidRule(t)) if t == text),
                "{text:?} should be rejected"
            );
        }
    }
}
