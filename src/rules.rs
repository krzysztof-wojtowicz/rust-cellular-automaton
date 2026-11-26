use std::fmt;
use std::str::FromStr;

use crate::error::{Error, Result};

pub mod brians_brain;
pub mod game_of_life;
pub mod langtons_ant;
pub mod life_like;
pub mod wireworld;

/// Which automaton to run.
///
/// Parsed from a rule name (`life`, `brain`, `ant`, `wire`, case ignored)
/// or, failing that, from a Life-like B/S rule string such as `B36/S23`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleKind {
    /// Conway's Game of Life
    Life,
    /// Brian's Brain
    Brain,
    /// Langton's Ant
    Ant,
    /// WireWorld
    Wire,
    /// Life-like rule given in B/S notation
    LifeLike(life_like::LifeLike),
}

impl FromStr for RuleKind {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        match text.to_ascii_lowercase().as_str() {
            "life" => Ok(Self::Life),
            "brain" => Ok(Self::Brain),
            "ant" => Ok(Self::Ant),
            "wire" => Ok(Self::Wire),
            _ => text.parse().map(Self::LifeLike),
        }
    }
}

/// Formats the rule the way it is given on the command line.
impl fmt::Display for RuleKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Life => f.write_str("life"),
            Self::Brain => f.write_str("brain"),
            Self::Ant => f.write_str("ant"),
            Self::Wire => f.write_str("wire"),
            Self::LifeLike(rule) => rule.fmt(f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_parsed_ignoring_case() {
        assert_eq!("life".parse::<RuleKind>().unwrap(), RuleKind::Life);
        assert_eq!("BRAIN".parse::<RuleKind>().unwrap(), RuleKind::Brain);
        assert_eq!("Ant".parse::<RuleKind>().unwrap(), RuleKind::Ant);
        assert_eq!("wire".parse::<RuleKind>().unwrap(), RuleKind::Wire);
    }

    #[test]
    fn rule_strings_are_parsed_as_life_like() {
        assert_eq!(
            "B36/S23".parse::<RuleKind>().unwrap(),
            RuleKind::LifeLike("B36/S23".parse().unwrap())
        );
    }

    #[test]
    fn unknown_rule_is_rejected() {
        assert!(matches!(
            "seeds".parse::<RuleKind>(),
            Err(Error::InvalidRule(t)) if t == "seeds"
        ));
    }
}
