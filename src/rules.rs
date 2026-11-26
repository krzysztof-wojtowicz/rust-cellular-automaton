use clap::ValueEnum;

pub mod brians_brain;
pub mod game_of_life;
pub mod langtons_ant;
pub mod wireworld;

/// Which automaton to run
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum RuleKind {
    /// Conway's Game of Life
    Life,
    /// Brian's Brain
    Brain,
    /// Langton's Ant
    Ant,
    /// WireWorld
    Wire,
}
