# Why `f128` won't compile, and why `println!` rejects it

Date: 2026-05-07
Topic: primitives

## Question

In `primitives/src/bin/integers.rs` I got these errors:

```
error[E0658]: the type `f128` is unstable
error[E0277]: `f128` doesn't implement `std::fmt::Display`
```

I think it's mainly because `f128` doesn't play well with `println!`?

## Answer

Half right. `Display` isn't implemented for `f128` — but that's a *symptom*. The root cause is that **`f128` is an unstable feature** behind a nightly-only feature gate (`#![feature(f128)]`, tracking issue [#116909](https://github.com/rust-lang/rust/issues/116909)). On stable Rust the type effectively doesn't exist for use, so the standard library hasn't bothered to implement traits like `Display` for it.

### Analogy — Rust's release channels

```
nightly      ┐  experimental wing — students can browse,
             │  but books may be re-shelved or rewritten any night
beta         │  the staging shelf — being checked before promotion
stable       ┘  the public collection — every book is final
```

`f128` is a manuscript drafted but not yet bound. Only nightly readers, and only with the `#![feature(f128)]` slip filled out, can borrow it.

### Why both errors fire together

```
your code ──▶ uses `f128` as a TYPE       ─▶ E0658 (unstable type)
          └─▶ formats `f128` with {}      ─▶ E0277 (no Display impl)
                                              (because the type itself is gated,
                                               nothing impls traits for it on stable)
```

Even on nightly with the feature gate enabled, `Display` still isn't implemented — you'd have to use `{:?}` (Debug).

### The fix — use `f64`

`f64` covers ~1.8×10³⁰⁸ with ~15 digits of precision. Plenty for `10 * 3 * (10 * 3) = 900`.

```rust
fn divide_two_numbers() -> f64 {
    let a: f64 = 10.0;
    let b: f64 = 3.0;
    println!("a divided by b is: {}", a / b);

    let x: f32 = 10.0;
    let y: f32 = 3.0;
    println!("x divided by y is: {}", x / y);

    // (x * y) is f32; cast up to f64 — Rust never auto-widens numerics.
    a * b * (x * y) as f64
}

fn main() {
    println!("Value: {:7}", divide_two_numbers());
}
```

Output:

```
a divided by b is: 3.3333333333333335   ← f64: ~15-digit precision
x divided by y is: 3.3333333            ← f32: ~7-digit precision
Value:     900
```

### Common pitfalls

| Mistake | What happens |
|---|---|
| `let z = a + x;` (`f64` + `f32`) | Compile error — Rust never auto-widens; need an `as` cast. |
| `let n: f128 = 1.0;` on stable | E0658 — the *type itself* is gated, even without printing. |
| `println!("{}", some_f128)` on nightly + feature flag | Still fails — use `{:?}` until `Display` lands. |
| Using `f128` "to be safe" | Almost always overkill; `f64` is the right default. |
| `{:7}` on floats | Works, but `{:7.2}` (width 7, 2 decimals) is usually what you want. |

### Cross-language contrast

- **TS / JS:** one number type (`f64`). No precision choices, no casts.
- **Python:** `float` is `f64`; higher precision via `decimal.Decimal` or `numpy.float128` (library, not language).
- **Go:** `float32` / `float64`, no quad type.

Rust is unusual in baking quad precision into the language at all — even though it's still cooking.

### Try this

```rust
println!("Value: {:10.4}", divide_two_numbers()); // "  900.0000"
println!("Value: {:<10}!",  divide_two_numbers()); // "900       !"
println!("Value: {:e}",     divide_two_numbers()); // "9e2"
```

Then change the return type to `f32` and watch `900` drift due to `f32` rounding inside `(x * y)`.

## Key takeaways

- `f128` is **unstable** — nightly-only behind `#![feature(f128)]`. The `Display` error is downstream of that.
- Default to `f64` unless you have a concrete precision need; `f32` only when memory/SIMD layout demands it.
- Rust never auto-widens numerics — every cross-type arithmetic op needs an explicit `as` cast.
- For unstable types you *can* enable, you often still need `{:?}` (Debug) instead of `{}` (Display) until trait impls land.
