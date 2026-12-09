# Concepts and fundamentals

## What Rust is for

Rust is a compiled, statically typed language used when control over resources and reliable behavior matter. The compiler checks types and borrowing before producing an executable. Safe Rust prevents many memory errors without a tracing garbage collector. It does not prove that your arithmetic, business rules, or input assumptions are correct. Compilation and an ownership learning curve are part of the trade-off. Start with the [official Rust Book](https://doc.rust-lang.org/book/) for the broader language.

## Tools and the development cycle

`rustup` manages toolchains, `rustc` compiles source, and Cargo coordinates building, running, and testing. A **package** has a `Cargo.toml` manifest. A **crate** is a compilation unit: it can be a library or an executable. This package contains one binary crate rooted at `src/main.rs`. Modules organize code within a crate; `use` brings names into scope.

The usual cycle is edit → `cargo check` → run → test. `cargo check` checks code without producing the final executable; `cargo build` produces it and `cargo run` builds as needed before execution. `cargo test` builds and executes tests. Cargo puts generated artifacts under `target/`. `Cargo.lock` records dependency versions, while an edition selects language compatibility rules; an edition is not a pinned compiler version. See the [Cargo Book](https://doc.rust-lang.org/cargo/).

## Values, types, and control flow

Bindings created with `let` are immutable unless marked `mut`. Types can often be inferred, but they still exist at compile time. Here `let mut total = 0_u32` chooses a mutable 32-bit unsigned integer. A number's type determines its range: `u32` cannot represent negative values or a value above 4,294,967,295. Floating-point types serve different purposes and are not used here.

A `String` owns growable UTF-8 text; a `Vec<T>` owns a growable sequence of values of type `T`. A slice such as `&[String]` views a sequence without owning it. The program receives strings from the shell and explicitly converts each one to a number. Rust does not silently interpret a string as arithmetic input.

Functions declare parameter and return types. Many Rust constructs are expressions: the final `Ok(total)` without a semicolon becomes the function's return value. `if` chooses a branch, `for` repeats work, and `match` handles alternatives. In this Lab a `for` loop processes every input, while `match` selects success or failure.

## Ownership and borrowing

An owned value has an owner responsible for its lifetime. Assigning a `String` to another binding normally **moves** ownership; using the original binding afterward is rejected. Simple types such as `u32` implement `Copy`, so assigning them leaves the original available. See [ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html).

A reference lets a function borrow a value. Shared references allow reading; mutable references provide exclusive access for mutation. The compiler restricts overlapping accesses and ensures references do not outlive their data. In the Lab, `main` lends `&inputs` to `sum_numbers` and can still read `inputs.len()` afterward. No string copies are needed for that call. See [borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html).

## Explicit outcomes

`Result<T, E>` has two variants: `Ok(T)` and `Err(E)`. `Option<T>` has `Some(T)` and `None`. They make failure or absence visible in a type. Parsing returns a `Result`; `checked_add` returns an `Option` when the result may not fit. The Lab converts absence into an error with `ok_or_else`. `?` passes a successful value onward or returns an error early. The outer `match` turns that outcome into output and an exit code. See [recoverable errors](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html) and [`u32` operations](https://doc.rust-lang.org/std/primitive.u32.html).

## Foundations beyond this Lab

Structs group related fields, while enums describe alternatives; `Result` and `Option` are examples of enums. An `impl` block adds associated functions and methods. Traits describe behavior that different types can provide, and generics let code work with multiple types under stated constraints. Lifetimes describe reference relationships; the compiler often infers them. These concepts are introduced here as vocabulary, not additional implemented features.

The Lab deliberately has no custom structs, async runtime, shared state, network service, or persistence. It demonstrates a single executable transforming arguments into an explicit outcome. Memory safety does not remove the need for tests or domain validation.
