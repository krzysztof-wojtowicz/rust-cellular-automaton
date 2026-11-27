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

    /// Neighbour counts (0..=8) for which `cell` is alive in the next
    /// generation under the rule `text`.
    fn alive_counts(text: &str, cell: LifeCell) -> Vec<usize> {
        let rule: LifeLike = text.parse().unwrap();
        (0..=8)
            .filter(|&n| {
                let neighbours: Vec<LifeCell> = (0..8)
                    .map(|i| {
                        if i < n {
                            LifeCell::Alive
                        } else {
                            LifeCell::Dead
                        }
                    })
                    .collect();
                rule.next_state(&cell, &neighbours) == LifeCell::Alive
            })
            .collect()
    }

    #[test]
    fn rule_string_sets_birth_and_survival_counts() {
        assert_eq!(alive_counts("B36/S23", LifeCell::Dead), [3, 6]);
        assert_eq!(alive_counts("B36/S23", LifeCell::Alive), [2, 3]);
        assert_eq!(alive_counts("b2/s", LifeCell::Dead), [2]);
        assert!(alive_counts("b2/s", LifeCell::Alive).is_empty());
        let rule: LifeLike = "b63/s32".parse().unwrap();
        assert_eq!(rule.to_string(), "B36/S23");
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
