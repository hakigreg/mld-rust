# Optional next iterations

The baseline Lab is complete without these changes. They are suggestions only, not implemented or verified. Work on one at a time and update tests and documentation to match the new behavior. None requires installing another crate.

1. **Add a maximum input value to the output.** Return a small `Summary` struct containing the total and maximum. Learn named fields and grouping related results. With `10 20 5`, observe total 35 and maximum 20; the existing count remains 3.
2. **Distinguish error kinds with an enum.** Replace string errors with variants for missing input, invalid input, and overflow. Learn enums and exhaustive matching. Keep the CLI messages unchanged while testing each error variant directly.
3. **Support signed integers.** Change the numeric domain to `i32`, retain checked addition, and update messages and tests. Learn how type choice affects representable values. Observe `10 -3` producing 7 and reject both positive overflow and negative underflow.
4. **Move the calculation into a library crate.** Put the reusable function in `src/lib.rs` and let the binary call it. Learn the distinction between package, crate, and module. Observe that CLI behavior stays the same while calculation tests live with the library.

After each iteration, run formatting, tests, Clippy, and the baseline exercise. If an iteration changes the input contract, revise the expected results explicitly. Do not install optional learning tools or dependencies without deciding that you want them first.
