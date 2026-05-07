# Binaries, modules, and what `cargo run` actually does

Date: 2026-05-06
Topic: cargo

## Question
The code in `primitives/src/type_anotations.rs` looks fine, but when I run `cargo run type_anotations.rs`, I get dead-code warnings about `multiply_two_decimal_numbers` and `main`, and the output is from `main.rs`, not from my file. Why?

```
warning: function `multiply_two_decimal_numbers` is never used
warning: function `main` is never used
Hello World, by Akwasi Konadu Akuoko
...
===================FLOATS=======================
```

## Answer

Three separate things are going on.

### 1. A binary crate has exactly one `main`

The line in `src/main.rs`:
```rust
mod type_anotations;
```
tells Cargo: "compile `src/type_anotations.rs` as a submodule of this crate." So both files end up in the same binary, and the binary has **one** entry point — the `main()` defined in `src/main.rs`. The `fn main()` in `type_anotations.rs` is just a regular function named `main` living inside the `type_anotations` module. It has no special meaning. Nobody calls it → dead code.

```
crate `primitives` (one binary, one entry point)
│
├── src/main.rs
│   └── fn main()  ← THE entry point. Everything else hangs off this.
│
└── src/type_anotations.rs       (pulled in by `mod type_anotations;`)
    ├── fn multiply_two_decimal_numbers(...)   never called → dead code
    └── fn main()                              not THE main → dead code
```

**Analogy:** `main.rs` is the front door. `mod foo;` adds a *room* to the house. You can label a door inside that room "main" — but the postman still only delivers to the front door. Position matters, not the label.

### 2. `cargo run type_anotations.rs` doesn't recompile that file

Anything after `cargo run` is **argv for the compiled program**, not input to the compiler:
```
cargo run type_anotations.rs
└─ compiles the crate normally
└─ runs ./target/debug/primitives "type_anotations.rs"
```
The string ends up in `std::env::args()` and is ignored. Rust isn't `python file.py`; it's a whole-crate compiler. If you ever want to pass real args, use `--`:
```
cargo run -- arg1 arg2
```

### 3. Module privacy

By default everything in a module is private. To call `multiply_two_decimal_numbers` from `main.rs`, mark it `pub`:
```rust
pub fn multiply_two_decimal_numbers(a: f64, b: f64) -> f64 { a * b }
```

## Three ways to actually run the function

### Option A — call from the real `main`
```rust
// src/main.rs
mod type_anotations;
use type_anotations::multiply_two_decimal_numbers;

fn main() {
    println!("{}", multiply_two_decimal_numbers(32.9392932, 45.4583433));
}
```
Drop the inner `fn main()` from `type_anotations.rs`; mark the function `pub`.

### Option B — multi-binary crate (recommended for this learning workspace)
Move topic files under `src/bin/`. Each file becomes its own binary target with its own `fn main()`. No `mod` line needed, no `Cargo.toml` edit.
```
primitives/
└── src/
    ├── main.rs                    cargo run
    └── bin/
        └── type_annotations.rs    cargo run --bin type_annotations
```
Future topics (`ownership.rs`, `borrowing.rs`, …) drop into `src/bin/` and stay independently runnable.

### Option C — `examples/`
```
primitives/
├── src/main.rs
└── examples/multiply.rs           cargo run --example multiply
```
Same rules — own `main`, no `mod` line.

## Pitfall summary

| Symptom | Cause |
|---|---|
| `function ... is never used` | Compiler sees the function (via `mod`) but nothing calls it. Call it, `pub` + import it, move to `src/bin/`, or `#[allow(dead_code)]`. |
| The wrong file runs | `cargo run` runs the *binary target*, not a file. Default = `main.rs`. Everything else needs `--bin <name>` or `--example <name>`. |
| `cargo run foo.rs` silently ignored | Args after `cargo run` go to program argv, not the compiler. |
| `cannot find function ... in module` | Item is not `pub`. Module-private by default. |

## Try this
Convert to Option B:
```bash
cd primitives
mkdir -p src/bin
git mv src/type_anotations.rs src/bin/type_annotations.rs
# remove `mod type_anotations;` from src/main.rs
cargo run                            # original main.rs
cargo run --bin type_annotations     # the new file
```

## Key takeaways
- One binary crate = one `fn main()`. Extra `main`s in submodules are just regular functions.
- `mod name;` includes a sibling file as a submodule of the same crate (and the same binary).
- `cargo run` accepts target selectors (`--bin`, `--example`), not file paths. Trailing words become argv for the compiled program.
- Items in a module are private by default — add `pub` to expose them.
- For per-topic runnable files, prefer `src/bin/<topic>.rs` (own binary) or `examples/<topic>.rs`.
