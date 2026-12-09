# Tutorial: sum numbers with a borrowed input list

## 1. Prepare the local shell

From the project directory:

```sh
cd /Users/greg/code/personal/mld_rust
source "$HOME/.cargo/env"
rustc --version
cargo --version
cargo build --offline --locked
```

The environment command makes an existing rustup installation available to the shell. It installs nothing. `--offline` prevents Cargo from accessing the network, and `--locked` requires the saved dependency resolution to remain unchanged. The manifest has no third-party dependencies. If prerequisites are missing, install them yourself using the [official instructions](https://rust-lang.org/install) before proceeding.

Cargo compiles the binary crate rooted at `src/main.rs`. Build artifacts are disposable; the manifest, lockfile, source, and learning guides are the files to keep. There is no server to configure or database to initialize.

## 2. Run a known input

```sh
cargo run --quiet --offline --locked -- 10 20 30
```

Expected stdout:

```text
Count: 3
Total: 60
```

The shell passes three strings. `env::args().skip(1)` omits the executable name, and `collect()` stores the remaining arguments in a `Vec<String>`. The type annotation tells Rust what collection to build. The program's exit status is 0.

## 3. Change one input and predict the effect

Replace only `30` with `5`. Before running, predict both lines:

```sh
cargo run --quiet --offline --locked -- 10 20 5
```

Expected stdout:

```text
Count: 3
Total: 35
```

The loop still visits three arguments. Each is parsed as `u32`, then added to the mutable accumulator. The total decreases by 25; the count does not change. This is the required run → change → observe exercise. Explain to yourself why changing an argument requires no source edit, whereas changing a function's implementation causes Cargo to rebuild it.

## 4. Follow ownership and error handling in the code

Open [src/main.rs](../src/main.rs). `main` owns the strings. `sum_numbers(&inputs)` borrows them through a slice, so the function neither consumes the vector nor needs a cloned copy. Inside the loop, `input` is a shared reference to a string. Parsing creates a numeric value from that text. The integer accumulator is local to the function.

`map_err` changes the parser's error into a beginner-readable message. `checked_add` supplies `None` if addition cannot fit in `u32`; `ok_or_else` turns it into `Err`. Each `?` ends the function immediately on failure, so no partial total is printed. On success, `Ok(total)` returns the total. The caller matches both alternatives and chooses stdout or stderr plus an exit code. These same ideas apply to parsing files and validating configuration in larger Rust programs. Consult the [Book's error-handling chapter](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html) for the general pattern.

## 5. Observe a failure

```sh
cargo run --quiet --offline --locked -- 10 hello
echo $?
```

Expected stderr, followed by the shell's status output:

```text
Error: invalid number "hello": expected an integer from 0 to 4294967295
Usage: mld-rust NUMBER [NUMBER ...]
1
```

Then run:

```sh
cargo run --quiet --offline --locked -- 4294967295 1
```

Expected stderr:

```text
Error: total exceeds 4294967295
Usage: mld-rust NUMBER [NUMBER ...]
```

Each input fits individually, but the sum does not. This distinction explains why parsing alone is insufficient. Rust's numeric range and [`checked_add`](https://doc.rust-lang.org/std/primitive.u32.html#method.checked_add) define the boundary used by this Lab.

## 6. Verify and finish

```sh
cargo fmt --check
cargo test --offline --locked
cargo clippy --offline --locked --all-targets -- -D warnings
```

The tests exercise totals, valid boundaries, malformed inputs, and overflow. Formatting checks layout; Clippy checks additional code patterns. Neither replaces running the program and inspecting its behavior. The process exits by itself; use `Ctrl+C` if you need to interrupt a command. Optional `cargo clean` removes build artifacts.

## Observed verification

On **2026-12-09**, with Rust and Cargo **1.100.1** on macOS Apple Silicon, the offline build succeeded, all three unit tests passed, formatting passed, and Clippy reported no warnings. Separate process checks verified exact successful stdout, empty stdout on failure, stderr messages, and exit codes:

| Arguments | Observed result | Exit |
| --- | --- | --- |
| `10 20 30` | Count 3, total 60 | 0 |
| `10 20 5` | Count 3, total 35 | 0 |
| `0` | Count 1, total 0 | 0 |
| `4294967295 0` | Count 2, total 4294967295 | 0 |
| No arguments | Missing-input error | 1 |
| `10 hello` | Invalid-number error | 1 |
| `-1`, `1.5`, `4294967296`, or an empty quoted argument, each in a separate run | Invalid-number error | 1 |
| `4294967295 1` | Overflow error | 1 |

The overflow case was also run successfully as an error check using `--release`: it returned status 1 with the same overflow message. No other platform or compiler version was tested. Non-Unicode OS arguments and exceptional OS failures were not tested. The optional extensions in guide 08 and the broader use cases in guide 03 are illustrative; they are not implemented or verified by this Lab.
