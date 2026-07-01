## CRAB POKER
Crab poker is an equity calculator for 4/5/6 card PLO. Most of the core calculations are based on https://github.com/andrewprock/pokerstove. This project also includes python bindings that support full PLO equity calculations in python which pokerstove does not have.

## Building

Build the Rust library and binary with Cargo:

```sh
cargo build --release
```

## Running

Run the example binary, which calculates equity for a sample two-hand game:

```sh
cargo run --release
```

## Python bindings

The python bindings are built with [maturin](https://www.maturin.rs/) using the `python` feature.

Install maturin (into a virtualenv):

```sh
pip install maturin
```

Build and install the `crab_poker` module into the active environment:

```sh
maturin develop --release
```

To build a distributable wheel instead:

```sh
maturin build --release
```

### Usage

```python
from crab_poker import Game

game = Game(["AhKdQcJdTh", "KhKcKs9c3d"])
print(game.eq_calc())
# [0.5737937714831168, 0.4262062285168832]

# an optional board can be supplied
game = Game(["AhKdQcJdTh", "KhKcKs9c3d"], board="2c7d9s")
print(game.eq_calc())
```
