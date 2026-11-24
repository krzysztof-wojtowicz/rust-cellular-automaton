# Cellular Automaton

The goal of this project is to create a framework and a terminal application for running Cellular Automaton simulations. Project is a homework assignment for a Programming in Rust course @ WUT.

[Instructions (ENG)](./lab_6_EN.pdf) <br>
[Instructions (PL)](./lab_6_PL.pdf)

The project deadline is 03.12.2026

## Project structure

```
src/
├── lib.rs            # library root: module declarations and re-exports
├── error.rs          # Error enum and Result alias
├── cell.rs           # Cell trait: state of a single cell
├── neighbourhood.rs  # Neighbourhood enum (Moore, VonNeumann) and neighbour offsets
├── rule.rs           # Rule trait: next state of a cell from its neighbours
├── grid.rs           # Grid<C> and EdgeMode (Dead, Wrap): get/set, step, Display
├── simulation.rs     # Simulation<C, R>: grid, rule and generation counter
├── test_utils.rs     # helpers shared by unit tests (test builds only)
└── main.rs           # terminal application
data/                 # sample patterns for simulations
```

The library (`lib.rs` and its modules) contains all simulation logic;
the application (`main.rs`) only parses arguments, runs the main loop and prints to the terminal.

---

**Author:** Krzysztof Wójtowicz<br>
**Course:** Programming in Rust (Programowanie w języku Rust) @ MiNI WUT