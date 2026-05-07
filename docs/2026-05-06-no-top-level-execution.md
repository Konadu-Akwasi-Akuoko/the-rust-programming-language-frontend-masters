# No top-level execution in Rust

Date: 2026-05-06
Topic: syntax

## Question
Check the code in `primitives/src/type_anotations.rs` — in Rust we can't do this, right? Top-level execution?

```rust
fn multiply_two_decimal_numbers(float_a: f64, float_b: f64) -> f64 {
    return float_a * float_b;
}

multiply_two_decimal_numbers(3.234, 4.232);
```

## Answer

Correct. Rust has **no top-level execution**. Every statement must live inside a function, and a binary's entry point is always `fn main()`.

### Analogy
Rust is a theater production. Nothing happens on stage until the director calls "action" — and the director only ever calls it from `main()`. Python and JavaScript modules are open-mic nights: any line at the top of a file runs as soon as the file is loaded.

### Why the file fails to compile
`rustc` only allows **items** at module scope — not expressions or statements. The call `multiply_two_decimal_numbers(3.234, 4.232);` is an expression, so the parser rejects it with `expected item, found ...`.

```
module scope (file)            function scope (inside { })
├── fn ...          ✅          ├── let x = ...;        ✅
├── struct / enum   ✅          ├── foo(1, 2);          ✅
├── const ...       ✅          ├── if ... { }          ✅
├── static ...      ✅          ├── for ... in ... { }  ✅
├── use ...;        ✅          └── return ...;         ✅
├── mod ...;        ✅
├── impl ...        ✅
└── foo(1, 2);      ❌
```

Items allowed at module scope: `fn`, `struct`, `enum`, `union`, `trait`, `impl`, `const`, `static`, `use`, `mod`, `type`, `extern`, macros (`macro_rules!`).

### The fix — wrap the call in `main`
```rust
fn multiply_two_decimal_numbers(float_a: f64, float_b: f64) -> f64 {
    float_a * float_b   // tail expression — no `return`, no `;`
}

fn main() {
    let result = multiply_two_decimal_numbers(3.234, 4.232);
    println!("{result}");   // 13.685688
}
```

Two idiom upgrades while we're here:
- Drop `return` + trailing `;` on the last expression — the block's tail expression is the return value.
- Function calls don't print themselves. Use `println!` to actually see the result.

### Contrast with other languages
| Language | `foo()` at top of file |
|---|---|
| Python | runs at import time |
| JavaScript / TypeScript | runs at module load |
| Go | only `var`/`const`/`func`/`type` allowed — same as Rust |
| Rust | only items allowed — same as Go |

### Common pitfalls
- Coming from Python, beginners try `let x = 5;` at module scope and get *"expected item, found keyword `let`"*. The fix: wrap in `fn main()`, or use `const X: i32 = 5;` if you genuinely want a module-level binding (must be `const`/`static`, must have a type annotation, must be a compile-time constant).
- Putting `println!("hi");` at the top of a file fails for the same reason — macros invoke at module scope only when their *expansion* is an item (e.g. `macro_rules!`), not when it produces a statement.

### Try this
Rename `type_anotations.rs` → `type_annotations.rs` (fix the typo) and turn it into a real module:

1. Move the file to `src/type_annotations.rs` (no `main`, just the function).
2. In `src/main.rs` add: `mod type_annotations;`
3. Call it: `type_annotations::multiply_two_decimal_numbers(3.234, 4.232)` from inside `main()`.

This is the idiomatic way to grow a learning crate — each topic becomes its own module under `src/`.

## Key takeaways
- Module scope accepts **items only** — `fn`, `struct`, `const`, `use`, `mod`, etc.
- Expressions and `let` bindings must live inside a function body.
- A binary crate's execution always starts at `fn main()`.
- For module-level "constants," use `const NAME: T = value;` (compile-time constant, type required).
- The idiomatic return is the tail expression — no `return`, no trailing `;`.
