# Rust Fundamentals — Minimum Lab Deployment

A local command-line program that adds whole numbers safely. One small path introduces Rust's types, variables, functions, iteration, ownership, borrowing, and recoverable errors: **arguments → parse → checked sum → result**.

Cargo builds Rust source into an executable. `main` owns a list of input strings; `sum_numbers` borrows that list and returns either a total or an error. No services, third-party crates, or network access are needed to build or run this Lab.

## Prerequisites and setup

Rust and Cargo must already be installed, along with the platform's native linker. This Lab was verified on macOS Apple Silicon with Rust/Cargo **1.100.1**, the Rust 2024 edition, and existing Apple Command Line Tools. Rustfmt and Clippy are used for checks. No additional dependencies were installed by the agent. Other toolchain versions and platforms were not tested.

```sh
cd /Users/greg/code/personal/mld_rust
source "$HOME/.cargo/env"
cargo build --offline --locked
```

The `source` command is needed only if Rust is not yet on your shell's PATH. `Cargo.lock` records this application's dependency resolution; the project has no external dependencies. There is no toolchain file that triggers an automatic Rust installation. If your tools are missing, stop and follow the [official installation guide](https://rust-lang.org/install) yourself before continuing.

## Run → change → observe

```sh
cargo run --quiet --offline --locked -- 10 20 30
```

```text
Count: 3
Total: 60
```

Predict what happens when you replace `30` with `5`, then run:

```sh
cargo run --quiet --offline --locked -- 10 20 5
```

```text
Count: 3
Total: 35
```

The number of inputs stays the same, while the loop computes a different total. Cargo's `--` separates its options from your program's arguments. `--quiet` hides Cargo progress messages.

Each input and the total must fit in `u32` (0 through 4,294,967,295). Try `cargo run --quiet --offline --locked -- 10 hello`: it prints an error and usage to stderr and exits with status 1. Missing inputs, negative numbers, fractions, oversized integers, and overflowing totals also fail. Successful runs print to stdout and exit with status 0. The program expects ordinary Unicode command-line arguments; unusual OS arguments containing invalid Unicode are outside this Lab's scope.

## Check and stop

```sh
cargo fmt --check
cargo test --offline --locked
cargo clippy --offline --locked --all-targets -- -D warnings
```

The program exits after each run; there is no background service to stop. Press `Ctrl+C` to interrupt a build or running command. Optional cleanup: `cargo clean` removes generated build artifacts; it does not remove source files.

## Files and learning guide

- [src/main.rs](src/main.rs): the complete program and three unit tests.
- [Cargo.toml](Cargo.toml): application metadata and edition; [Cargo.lock](Cargo.lock): dependency lockfile.
- [01 — Concepts and fundamentals](mld/01-concepts-and-fundamentals.md): Rust's general model and vocabulary.
- [02 — Tutorial](mld/02-tutorial.md): guided exercise, code walkthrough, and observed verification.
- [03 — Use cases](mld/03-use-cases.md): where Rust fits and its trade-offs.
- [04 — Essential links](mld/04-essential-links.md): official learning references.
- [05 — GitHub repositories](mld/05-github-repositories.md): source and exercises to inspect.
- [06 — Best practices](mld/06-best-practices.md): habits for reliable Rust programs.
- [07 — Bad practices](mld/07-bad-practices.md): common mistakes and alternatives.
- [08 — Next iterations](mld/08-next-iterations.md): small optional extensions, not implemented.
- [MINIMUM_LAB_DEPLOYMENT.md](MINIMUM_LAB_DEPLOYMENT.md): Lab scope and completion requirements.

Verified on **2026-12-09**: offline build, the run/change exercise, three passing unit tests, formatting, and Clippy with no warnings. Process checks verified output streams and exit codes for eleven input cases; overflow was also checked in a release build. See the tutorial for the results and limits of verification.
