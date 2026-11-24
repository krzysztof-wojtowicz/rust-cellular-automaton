//! Cellular automaton simulation framework.

pub mod error;
pub mod cell;
pub mod grid;
pub mod neighbourhood;
pub mod rule;

pub use error::{Error, Result};
