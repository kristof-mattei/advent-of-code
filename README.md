# Advent of Code

Shared code for the `advent-of-code-<year>` repositories.

# Features

- `Parts` and `PartSolution`, the interface each day implements
- `solution!`, which derives the day from the file name of `src/bin/<day>.rs` and generates `main`
- `test_part_1!`, `test_part_2!`, `test_example_part_1!` and `test_example_part_2!`, which compare a part against `data/inputs/<day>.txt` or `data/examples/<day>.txt`
- grids, binary trees, and readers for `data/inputs` and `data/examples`

The `test_part_1!` and `test_part_2!` macros skip the comparison when `CI` is set, because puzzle inputs are not committed.

# Usage

The crate is not published to crates.io, `advent-of-code` there is a different crate. Depend on this repository instead:

```toml
[dependencies]
advent-of-code = { git = "https://github.com/kristof-mattei/advent-of-code" }
```

## License

MIT, see [LICENSE](./LICENSE)

`SPDX-License-Identifier: MIT`
