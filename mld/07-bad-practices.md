# Common Rust mistakes and better approaches

These examples describe pitfalls to recognize; they are not additional features or intentionally broken code shipped in the Lab.

## Treating a move as a copy

For an owned string, `let second = first;` normally transfers ownership. Trying to use `first` afterward is a compile-time error. This differs from copying a `u32`, and it can surprise beginners moving from languages with implicit shared references. Decide whether the receiving function needs ownership or merely temporary access. In the latter case, borrow the value. The Lab keeps `inputs` usable by passing `&inputs`. See [ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html).

## Cloning to silence every ownership error

Adding `.clone()` without understanding the data flow can hide a poor interface and introduce repeated allocations. A clone is appropriate when an independent owned value is actually needed, not simply whenever a diagnostic appears. Read where the move occurred and consider borrowing or rearranging the order of operations. Conversely, do not force every API to borrow when it genuinely needs to retain its data. The goal is clear ownership, not a universal ban on copying.

## Unwrapping untrusted input

`text.parse::<u32>().unwrap()` panics if a user types `hello`. That turns a routine validation failure into an abrupt failure path. Return a `Result` and give the user a message they can act on. `unwrap` and `expect` can have a place in tests or for well-justified invariants, but ordinary external input is not an invariant. The Lab handles parsing errors and exits with status 1. See the [error-handling guide](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html).

## Assuming arithmetic cannot overflow

Individually valid numbers can produce a total outside the chosen type. Ordinary addition's overflow behavior depends on overflow-check settings; relying on a debug run alone can miss a different release behavior. Use checked arithmetic when exceeding the range should be rejected. In this Lab, `4294967295 1` must fail in both profiles. A wider type may postpone a limit but does not establish a general overflow policy. See the [`u32` reference](https://doc.rust-lang.org/std/primitive.u32.html).

## Mixing shared access and mutation carelessly

Holding a reference into a vector while changing that vector's storage can invalidate assumptions in languages without Rust's checks. Rust restricts such conflicting access; the error is information about your data flow. Shorten the borrow's use, do the mutation first, or redesign the operation. Do not reach for `unsafe` just to bypass a diagnostic. Unsafe code places additional correctness obligations on the programmer; it is not needed for this Lab. See [references and borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html).

## Confusing strings with arrays of characters

Rust strings contain UTF-8 bytes, and a character may occupy multiple bytes. Code that assumes a byte offset always marks a character boundary can fail. Direct integer indexing of `String` is not supported as a general character-access operation. Choose byte processing, Unicode scalar iteration with `chars()`, or a more specialized text model according to the problem. This Lab parses whole argument strings, so it does not need to index text. The [Rust Book](https://doc.rust-lang.org/book/) explains collections and strings in more depth.

## Confusing compilation with correctness

A program can compile while adding the wrong values or printing failure messages to the wrong stream. Types and borrow checking solve important classes of problems, but do not understand every requirement. Predict output, run representative inputs, and check failure cases. The Lab's exercise intentionally asks for a prediction before execution so that running the program becomes a test of understanding.

## Overbuilding the first program

A framework, async runtime, elaborate trait hierarchy, or external argument parser would make this small exercise harder to inspect. Add them when the actual problem requires them. Likewise, silently ignoring malformed arguments or returning zero for missing input would obscure this Lab's stated contract. Small programs still benefit from explicit rules and useful errors.
