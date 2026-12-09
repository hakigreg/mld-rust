# Best practices for learning and using Rust

## Make ownership visible in function interfaces

Choose parameters according to what the function needs to do. Borrow when it only needs temporary access; take ownership when it must keep or consume a value. Prefer a slice such as `&[String]` to `&Vec<String>` for a function that only reads a sequence: the slice describes the needed capability without requiring a particular owning container. This is the interface used by `sum_numbers`. See the [borrowing chapter](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html).

Use `&str` for a read-only view of text when writing your own string-processing functions. Use `String` when you need owned text. These choices often reduce unnecessary allocations while making the caller's responsibilities clearer. More flexible interfaces are useful when they simplify callers; they are not a reason to introduce generics everywhere.

## Choose types and validate boundaries deliberately

Represent the domain with appropriate types. Counts may fit unsigned integers; temperatures can be negative; currency generally needs a deliberate exact representation rather than casual floating-point arithmetic. A successful parse only says that text fits the chosen numeric type, not that it satisfies all application rules.

In this Lab, `u32` intentionally limits both inputs and the total. `checked_add` makes exceeding the limit an explicit outcome in every build profile. In other programs, rejecting, saturating, wrapping, or using a wider type may each be correct, but the choice should follow the domain. Consult the [`u32` API](https://doc.rust-lang.org/std/primitive.u32.html) rather than assuming all arithmetic operations behave identically.

## Return expected failures to the caller

Invalid input is a normal possibility. Return `Result` from fallible functions, attach useful context, and let the application boundary choose how to display failures. This Lab uses string errors to keep the example small and `?` to return early. For a library where callers must distinguish several error kinds, a custom error enum is often a better interface; that extension is not implemented here.

Keep printing out of the calculation function. Doing so lets tests inspect a result directly and lets another caller choose a different presentation. `main` converts the Lab's outcome to stdout or stderr and a meaningful process status. See [recoverable errors](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html).

## Use compiler feedback and focused checks

Work in small edits, read the first compiler diagnostic carefully, and use `cargo check` for feedback during development. Run the formatter to keep syntax layout consistent and Clippy to catch additional suspicious patterns. Understand a suggested fix before applying it; passing a lint is not proof of correctness.

Tests should cover externally meaningful behavior: an ordinary total, zero, the maximum allowed number, malformed input, and an overflowing sum. The Lab's three unit tests cover those boundaries. Process checks additionally confirm exit codes and output streams, which unit tests of the pure function cannot prove. Add tests when a behavior or failure mode warrants them, rather than counting tests as a quality metric.

## Keep the project understandable and reproducible

Use Cargo's normal layout, keep the application lockfile, and record the compiler used for verification. Add crates only when they solve a real problem. External crates add maintenance and version decisions; the standard library is enough for this Lab. Offline builds demonstrate that this project's compilation requires no registry download after Rust itself is installed. See the [Cargo Book](https://doc.rust-lang.org/cargo/).

As a program grows, introduce modules around responsibilities and document public behavior. Keep mutation narrow, prefer clear code before micro-optimizing, and measure performance using realistic inputs. The present calculation is too small to justify parallelism, complex abstractions, or benchmark infrastructure. These are general practices; this Lab does not claim to validate a production architecture.
