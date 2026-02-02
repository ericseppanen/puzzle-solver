# Calendar Puzzle Solver

This repository includes a Rust library that can solve a calendar puzzle.

It includes a CLI to solve for a particular date:

```txt
$ /home/eric/work/rust/puzzle-solver/target/debug/puzzle-solver -h
Usage: puzzle-solver [OPTIONS] <MONTH> [DAY]

Arguments:
  <MONTH>  Month as an integer (1-12)
  [DAY]    Day as an integer (1-31)

Options:
      --find-all     Find all solutions, not just one
      --top-only     Only use the tiles top-side up
      --bottom-only  Only use the tiles bottom-side up
  -h, --help         Print help
```

It also includes a wasm client for web browsers: <http://codeandbitters.com/puzzle>
