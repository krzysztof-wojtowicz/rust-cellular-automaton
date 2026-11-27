# Cellular Automaton

A framework and a terminal application for running cellular automaton simulations.
Homework assignment for the Programming in Rust course @ WUT.

[Instructions (ENG)](./lab_6_EN.pdf) · [Instructions (PL)](./lab_6_PL.pdf)

## Project structure

```
src/
├── main.rs               # application: CLI arguments (clap), starting grid, terminal setup, errors
├── tui.rs                # TUI (ratatui + crossterm): main loop, keys, drawing
├── lib.rs                # library root: modules and re-exports
├── error.rs              # Error enum (thiserror) and Result alias
├── cell.rs               # Cell trait
├── neighbourhood.rs      # Neighbourhood enum (Moore, VonNeumann)
├── rule.rs               # Rule trait
├── grid.rs               # Grid<C>, EdgeMode, pattern parsing and pasting
├── simulation.rs         # Simulation<C, R>
├── rules.rs              # RuleKind (rule selection from the CLI)
├── rules/
│   ├── game_of_life.rs   # Game of Life
│   ├── brians_brain.rs   # Brian's Brain
│   ├── langtons_ant.rs   # Langton's Ant
│   ├── wireworld.rs      # WireWorld
│   └── life_like.rs      # Life-like rules from B/S strings
└── test_utils.rs         # test helpers
data/                     # sample patterns
ADDITIONS                 # implemented extra features
```

The library holds all simulation logic; `main.rs` and `tui.rs` only parse arguments,
run the main loop and draw. Every module has its own unit tests (`cargo test`).

Neighbour order passed to rules: `Moore` – row by row, top-left to bottom-right;
`VonNeumann` – up, right, down, left.

### Pattern symbols

| Automaton     | Symbols                                                                    |
|---------------|----------------------------------------------------------------------------|
| Game of Life  | `.` dead, `#` alive                                                        |
| Brian's Brain | `.` off, `#` on, `o` dying                                                 |
| Langton's Ant | `.` white, `#` black, `^ > v <` ant on white, `U R D L` ant on black       |
| WireWorld     | `.` empty, `#` conductor, `@` head, `&` tail                               |

## Usage

```
cargo run -- --rule life --file data/life_glider.txt --edge wrap
```

| Option         | Description                                         | Default |
|----------------|-----------------------------------------------------|---------|
| `-r, --rule`   | `life`, `brain`, `ant`, `wire` or a B/S string      | `life`  |
| `-f, --file`   | pattern file (centred); random grid if omitted      | —       |
| `-w, --width`  | grid width                                          | `60`    |
| `-h, --height` | grid height                                         | `30`    |
| `-e, --edge`   | `dead` or `wrap`                                    | `dead`  |
| `-s, --steps`  | number of generations                               | `1000`  |
| `-d, --delay`  | delay between generations in ms                     | `100`   |
| `--help`       | show help (`-h` is taken by `--height`)             |         |

### Sample patterns

| File                       | Rule    | Description                                                        |
|----------------------------|---------|--------------------------------------------------------------------|
| `data/life_blinker.txt`    | `life`  | period-2 oscillator                                                |
| `data/life_glider.txt`     | `life`  | glider                                                             |
| `data/life_gosper_gun.txt` | `life`  | Gosper glider gun                                                  |
| `data/brain_block.txt`     | `brain` | 2×2 block of on cells                                              |
| `data/brain_glider.txt`    | `brain` | glider moving right, one cell per generation                       |
| `data/brain_gliders.txt`   | `brain` | four gliders flying apart (collide with `--edge wrap`)             |
| `data/brain_chaos.txt`     | `brain` | small seed that grows into chaotic activity                        |
| `data/ant_single.txt`      | `ant`   | single ant on a white grid                                         |
| `data/wire_example.txt`    | `wire`  | two clocks feeding a gate                                          |
| `data/wire_clock.txt`      | `wire`  | loop with two electrons, emits a pulse every 13 generations        |
| `data/wire_diodes.txt`     | `wire`  | clocks feeding a forward diode (passes) and a reverse one (blocks) |
| `data/wire_gates.txt`      | `wire`  | OR and XOR gates fed with all input combinations                   |

## TUI

| Key                | Action                                  |
|--------------------|-----------------------------------------|
| `Space`            | pause / resume                          |
| `n`                | one generation (while paused)           |
| `+` (or `=`) / `-` | faster / slower                         |
| arrows             | move the cursor                         |
| `Enter`            | switch the cell to its next state       |
| `q`, `Ctrl+C`      | quit                                    |

## Life-like rules

`--rule` accepts `B<digits>/S<digits>`: digits after `B` are neighbour counts at which a dead
cell is born, after `S` – at which an alive cell survives.

```
cargo run -- --rule B36/S23 --edge wrap   # HighLife
```

## Additional automaton: WireWorld

[WireWorld](https://en.wikipedia.org/wiki/Wireworld) simulates electronic circuits
(Moore neighbourhood, `--rule wire`):

- empty stays empty,
- head → tail,
- tail → conductor,
- conductor → head if 1 or 2 neighbours are heads.

`data/wire_example.txt` contains two clocks feeding a gate:

```
cargo run -- --rule wire --file data/wire_example.txt
```

More circuits: `data/wire_clock.txt` (clock), `data/wire_diodes.txt` (diodes) and
`data/wire_gates.txt` (OR and XOR gates) – see [Sample patterns](#sample-patterns).

## Features not described in the assignment

**Cell state chart** – a bar chart in the side panel showing what share of the grid is in
each state (e.g. `Off`, `On`, `Dying` with `12.5%`). It shows how an automaton evolves, e.g.
the Game of Life population settling down or the black area left by Langton's ant growing.

## Favourite module

`main.rs`, thanks to the `clap` library. I really like how it handles argument parsing
on its own and generates `--help` automatically from doc comments and `#[...]` attributes
in the code.

---

**Author:** Krzysztof Wójtowicz<br>
**Course:** Programming in Rust (Programowanie w języku Rust) @ MiNI WUT
