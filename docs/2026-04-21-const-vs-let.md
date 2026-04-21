# `const` vs `let` in Rust

Date: 2026-04-21
Topic: bindings

## Question
const vs let in rust

## Answer

Both bind a name to a value, but they live in completely different worlds — one at **compile time**, the other at **runtime**.

### Real-world analogy

- **`const`** is like a fact pre-printed in every copy of a textbook: "π ≈ 3.14159". When a reader cites π, the book doesn't phone the printer — the value is already baked into the page. The compiler does the same: it *inlines* the constant everywhere you use it.
- **`let`** is like writing in your own notebook as the day unfolds. The notebook has a physical slot (a stack frame) allocated while you're working, and what goes in is decided the moment you reach that line.

### The core contrast

| | `const` | `let` |
|---|---|---|
| Evaluated | Compile time | Runtime |
| Type annotation | **Required** | Optional (inferred) |
| Value must be | A *const expression* | Any expression |
| Mutability | Always immutable (no `mut`) | Immutable by default, opt in with `mut` |
| Where it lives | Inlined at each use site; no fixed address | A stack slot (or register) |
| Scope allowed | Module, function, block | Function, block |
| Naming convention | `SCREAMING_SNAKE_CASE` | `snake_case` |
| Shadowing | No | Yes |

### Runnable example

```rust
const MAX_RETRIES: u32 = 3;               // type required; value must be known at compile time
const GREETING: &str = "hello";           // &'static str — lives for the whole program

fn main() {
    let attempts = 0;                     // type inferred as i32; computed at runtime
    let mut balance: f64 = 100.0;         // mutable because of `mut`
    balance -= 10.0;

    // const can be declared *inside* a function too — still compile-time.
    const TAX_RATE: f64 = 0.08;
    let total = balance * (1.0 + TAX_RATE);

    println!("{GREETING}, total = {total}, max retries = {MAX_RETRIES}");
}
```

### What "const expression" means in practice

```rust
const A: u32 = 2 + 2;                     // ok — arithmetic on literals
const B: u32 = A * 10;                    // ok — other consts are fine
const C: usize = "hello".len();           // ok — `str::len` is a `const fn`

// const D: u64 = std::time::SystemTime::now()... // compile error: not a const expression
// let n = 5;
// const E: i32 = n;                       // compile error: `let` values aren't known at compile time
```

If the right-hand side would require *running* code (syscalls, allocation, reading a variable), it can't be a `const`.

### Memory picture

```
         compile time                          runtime
         ────────────                          ───────
                                                main() stack frame
 const MAX_RETRIES: u32 = 3                    ┌────────────────────┐
           │                                   │ attempts: 0        │   ← let
           │   inlined at every use site       │ balance: 90.0      │   ← let mut
           ▼                                   │ total:   97.2      │   ← let
 println!("...{}", 3 /* ← not a variable */)   └────────────────────┘
```

There is **no single memory address** for `MAX_RETRIES`. Each use site gets its own copy of the literal `3`. That's why you can't take `&MAX_RETRIES` and assume it equals another `&MAX_RETRIES` — you'd want `static` for that (a single fixed address, also compile-time).

### Compared to other languages

- **TypeScript**: TS `const` only forbids *reassignment* at runtime (`const x = fetchThing()` is legal). Rust's `const` is stricter — it's more like a top-level `const PI = 3.14` where every reference to `PI` is known to the compiler. Rust's `let` (without `mut`) is closer to TS's `const`.
- **Python**: Python has no true constant; `ALL_CAPS` is convention only. Rust's `const` is enforced.
- **Go**: Very similar split — Go's `const` is compile-time, `var`/`:=` is runtime.

### Common pitfalls

1. **Forgetting the type annotation on `const`.** `const X = 5;` won't compile — you must say `const X: i32 = 5;`. The compiler refuses to guess because the constant is inlined everywhere and its type affects every use site.
2. **Trying to put a runtime value in a `const`.** `const NOW: u64 = std::time::SystemTime::now()...` fails. Use `let` (or `lazy_static`/`OnceLock` if you want a one-time runtime init).
3. **Reaching for `const` when you really want `static`.** If you need a single shared immutable value with a fixed address (e.g. a global buffer you hand out `&` references to), use `static X: T = ...`. `const` duplicates the value at each use.
4. **Expecting to shadow a `const`.** Inside a scope you *can* declare a `let` with the same name, but you cannot re-declare the same `const` in the same scope.

### Try this

Paste into `primitives/src/main.rs` and run `cargo check` — predict each error before the compiler tells you:

```rust
fn main() {
    const LIMIT = 10;             // (a) missing type — why?
    let n = 5;
    const DOUBLED: i32 = n * 2;   // (b) why does this fail even though n is tiny?
    const GREETING: String = String::from("hi"); // (c) what's wrong with this one?
}
```

Then fix each: (a) add `: i32`, (b) change `n` to a `const` too, (c) switch to `&str` — `String` allocates on the heap at runtime, so it can't be a `const`. That last one is the most instructive: it shows why `&'static str` is everywhere in Rust — string *literals* are compile-time data, `String`s are not.

## Key takeaways
- `const` = compile-time, inlined at every use, always immutable, requires an explicit type, value must be a const expression.
- `let` = runtime binding with a real stack slot; type is usually inferred; add `mut` for mutability; can be shadowed.
- `const` has no fixed memory address (each use site gets its own copy); for a single shared immutable address, use `static`.
- String literals (`&'static str`) fit in `const`, but heap-allocated `String`s don't — allocation happens at runtime.
