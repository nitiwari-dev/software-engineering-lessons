# Fun with Rust

A hands-on path through Rust, using small examples to build from basic syntax to systems programming. Each lesson should explain the idea, include a runnable example, and add tests where behavior can be tested.

## Setup

Install Rust and Cargo with [rustup](https://rustup.rs/), then run this project from this directory:

```sh
cargo run
cargo test
```

To compile and run the source file directly with `rustc` (from this directory):

```sh
rustc src/main.rs -o /tmp/fun-with-rust
/tmp/fun-with-rust
```

IntelliJ IDEA Ultimate can open this directory as a Cargo project when the Rust plugin is installed.

## Learning path

- [ ] Variables, mutability, scalar and compound types
- [ ] Functions, control flow, and modules
- [ ] Ownership, moves, borrowing, and slices
- [ ] Structs, enums, pattern matching, and methods
- [ ] Error handling with `Option`, `Result`, and `?`
- [ ] Collections, strings, and iterators
- [ ] Generics, traits, and lifetimes
- [ ] Unit and integration tests
- [ ] Threads, channels, and shared state
- [ ] A small command-line application

Each concept has its own `.rs` file under `src/`: `variables.rs`, `functions.rs`, `ownership.rs`, `moves.rs`, `borrowing.rs`, and `slices.rs`. `main.rs` declares these modules and calls each `run()` function, so `cargo run` prints all examples in sequence.
