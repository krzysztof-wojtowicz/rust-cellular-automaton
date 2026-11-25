//! Cellular automaton simulation framework.

pub mod cell;
pub mod error;
pub mod grid;
pub mod neighbourhood;
pub mod rule;
pub mod rules;
pub mod simulation;

pub use error::{Error, Result};

#[cfg(test)]
mod test_utils;
