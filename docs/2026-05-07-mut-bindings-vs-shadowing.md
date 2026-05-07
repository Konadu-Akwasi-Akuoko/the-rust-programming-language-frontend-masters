# Making a boolean mutable — `let mut` vs shadowing

Date: 2026-05-07
Topic: bindings

## Question

In `primitives/src/bin/booleans_conditionals_expressions.rs` how can I make the boolean not immutable?

```rust
fn main() {
    let going = true;

    if going {
        println!("Kofi is going");
        going = false       // error: cannot assign twice to immutable variable
    } else {
        println!("Kofi is not going");
    }
}
```

## Answer

Bindings in Rust are **immutable by default**. To allow reassignment, opt in with `mut`:

```rust
let mut going = true;
//  ^^^ this is the only change needed
```

### Analogy — permanent marker vs pencil

```
let going = true;        // permanent marker — name is fixed to this value
let mut going = true;    // pencil — you can erase and rewrite
```

Most languages give you the pencil by default and make you ask for the marker (TS's `const`, Java's `final`, Kotlin's `val`). Rust flips it: marker is the default, pencil costs you a `mut` keyword. The payoff is that every mutable binding is visible at the declaration site — a reader can scan a function and instantly know which variables change over time.

### Cross-language contrast

| Language | Mutable default | Immutable opt-in |
|---|---|---|
| JavaScript / TypeScript | `let x = 1` | `const x = 1` |
| Python | `x = 1` (mutable) | no language-level immutability |
| Go | `var x = 1` / `x := 1` | `const x = 1` (compile-time only) |
| Rust | `let mut x = 1` | `let x = 1` ← default |

### Two related issues in the same snippet

1. **Missing semicolon on `going = false`.** Without `;`, that line becomes the *tail expression* of the `if` arm. Assignments evaluate to `()`, so it compiles, but the intent is wrong — it should be a statement, not an expression that yields a value. Add `;`.
2. **`unused_assignments` warning.** After fixing the mutability error, the compiler notices that `going = false` is never read afterwards — the value is dead. Warning, not error. Either read `going` after the assignment or remove the assignment.

### Common pitfall — shadowing is not mutation

Beginners often reach for this and think they've solved it:

```rust
let going = true;
let going = false;   // ← compiles, but this is SHADOWING, not mutation
```

This creates a *brand-new* binding that happens to reuse the name. The original `going` still existed for its scope; the new one just hides it from this point onward. Two distinct things have shared the name; nothing was actually mutated.

Shadowing is genuinely useful in different scenarios:

```rust
// Changing type while keeping the same name — common with parsing
let count = "42";                  // &str
let count: u32 = count.parse().unwrap();   // u32 — different binding, same name

// Wrapping a value through transformations
let name = "  Kofi  ";
let name = name.trim();            // shorter binding shadows longer one
```

But for "this variable's value changes as the program runs" (counters, flags, accumulators), `mut` is the right tool.

### Memory model

```
let mut going = true;
                ┌──────────┐
stack:  going ──▶│  true    │   ← same memory cell
                 └──────────┘
going = false;
                 ┌──────────┐
stack:  going ──▶│  false   │   ← cell overwritten in place
                 └──────────┘

vs. shadowing:

let going = true;
                 ┌──────────┐
stack:  going₁ ──▶│  true    │
                  └──────────┘
let going = false;
                  ┌──────────┐
        going₁ ──▶│  true    │   ← still alive, just hidden
                  ├──────────┤
        going₂ ──▶│  false   │   ← new binding, new cell
                  └──────────┘
```

### Try this

After fixing it to compile, swap the order so the assignment happens *before* the print, then add `println!("final: {going}");` after the `if`/`else`. The `unused_assignments` warning goes away because the value is now actually read.

Then try replacing `let mut going = true;` with `let going = true; let going = false;` and see how the code behaves differently — that's the shadowing path.

## Key takeaways

- Bindings are immutable by default; add `mut` to allow reassignment: `let mut x = …`.
- `let x = …; let x = …;` is **shadowing**, not mutation — a new binding that hides the old one (different memory cell, possibly different type).
- Use `mut` when a single value changes over time. Use shadowing to transform a value through types/stages while reusing the name.
- Statements end in `;` inside blocks — without it, the line becomes a tail expression of the surrounding block.
- `unused_assignments` is a warning telling you a write is dead — either read the value or remove the write.
