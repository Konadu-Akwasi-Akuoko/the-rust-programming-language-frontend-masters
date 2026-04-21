# Compile time vs runtime in Rust

Date: 2026-04-21
Topic: compilation-model

## Question
Compile time vs runtime in Rust.

## Answer

### The analogy: restaurant prep vs service
- **Compile time** = the kitchen before opening. Menu verified, recipes tested, ingredients counted, health inspector signed off. Slow, meticulous, and if anything's wrong, the doors don't open.
- **Runtime** = service hours. Orders fly, plates move, no time to second-guess. Everything had to be settled in prep.

Rust's distinctive move: it pushes an unusual amount of work into prep so service is lean. Python does almost everything during service (types, method lookup, attribute access). Rust checks ownership, lifetimes, types, trait impls, generic expansions, and a surprising amount of arithmetic *before* a single instruction runs.

### What happens where

```
Source (.rs)
    │
    ▼
╔══════════════════ COMPILE TIME ══════════════════╗
║  parse → type-check → borrow-check →             ║
║  trait resolution → monomorphize generics →      ║
║  const eval → macro expansion → LLVM opt →       ║
║  machine code                                    ║
╚══════════════════════════════════════════════════╝
    │   (binary already contains: specialized
    │    generic code, resolved calls, const values,
    ▼    vtables for each dyn Trait type)
╔══════════════════ RUNTIME ═══════════════════════╗
║  heap allocation (Box/Vec/String) ·              ║
║  dyn dispatch via vtable ·                       ║
║  RefCell / Mutex borrow checks ·                 ║
║  I/O, syscalls · panics                          ║
╚══════════════════════════════════════════════════╝
```

The borrow checker is *purely* compile-time. Once the binary ships, there's no "borrow police" at runtime — the proof already happened. That's why Rust gets memory safety without a garbage collector. `RefCell` is the exception that proves the rule: it defers the borrow check to runtime, paying with panic risk and a small counter bump per borrow.

### Example 1 — `const` vs `let`

```rust
const MAX: usize = 100 * 60;  // computed by the compiler; baked into the binary
let max         = 100 * 60;   // a runtime expression (optimizer usually folds it)

fn main() {
    // This works — array length must be known at compile time:
    let buf: [u8; MAX] = [0; MAX];

    // This does NOT compile — `max` is a runtime value:
    // let buf: [u8; max] = [0; max];
    //                ^^^ expected compile-time constant

    println!("{}", buf.len());
}
```

Rule: anywhere you see a type like `[T; N]`, `N` *must* be known at compile time. Need a runtime-sized buffer? Use `Vec<T>`.

### Example 2 — generics (compile-time) vs trait objects (runtime)

```rust
use std::fmt::Display;

// Generic — monomorphized: compiler generates one copy per concrete T.
fn print_static<T: Display>(x: T) {
    println!("{x}");
}

// Trait object — one function, vtable lookup at each call.
fn print_dyn(x: &dyn Display) {
    println!("{x}");
}

fn main() {
    print_static(42);         // emits print_static::<i32>
    print_static("hello");    // emits print_static::<&str>   ← different function
    print_dyn(&42);           // same function, vtable -> <i32 as Display>::fmt
    print_dyn(&"hello");      // same function, vtable -> <&str as Display>::fmt
}
```

```
monomorphization (compile time)        dyn dispatch (runtime)
──────────────────────────────        ──────────────────────────
print_static::<i32>(42) ─┐            print_dyn(&x: &dyn Display)
print_static::<&str>("h")┤                     │
print_static::<f64>(3.14)┘                     ▼
  three real functions                  (ptr, vtable_ptr)
  in the final binary                          │
                                               ▼  indirect call
                                         <T as Display>::fmt
```

Trade-off: generics → bigger binary, faster calls (often inlined). Trait objects → smaller binary, indirect call (one pointer hop).

### Contrast with other languages

| Language   | Types | Method dispatch | Mem mgmt |
|------------|-------|-----------------|----------|
| Python     | runtime | runtime (dict lookup) | runtime (GC) |
| TypeScript | compile (erased) | runtime (JS) | runtime (GC) |
| Go         | compile | mostly static, interfaces runtime | runtime (GC) |
| **Rust**   | **compile** | **mostly static (monomorph), `dyn` runtime** | **compile-time ownership; no GC** |

### Pitfalls

1. **Assuming `let x = expensive()` runs at compile time.** It doesn't — only `const`/`static` expressions are evaluated by the compiler. The optimizer *may* fold it, but you can't rely on that for array lengths.
2. **Uninstantiated generics hide bugs.** A generic that's never called with a concrete type may still compile even if it would fail monomorphization. The error shows up the moment someone uses it.
3. **Thinking `dyn Trait` is "just like" `<T: Trait>`.** They're different: `dyn` erases the type (one code path, runtime vtable), generics preserve it (many code paths, static dispatch). Only `dyn` supports heterogeneous collections like `Vec<Box<dyn Animal>>`.
4. **Forgetting macros run at compile time.** `println!` parses its format string *during compilation* — that's why `println!("{x}", x=1)` errors at the compiler, not the runtime.

### Try this

Drop into `primitives/src/main.rs`:

```rust
// Compile-time loop — the compiler runs this `while` during compilation.
const SUM_TO_100: u32 = {
    let mut sum = 0;
    let mut i = 0;
    while i < 100 {
        sum += i;
        i += 1;
    }
    sum
};

fn main() {
    println!("sum = {SUM_TO_100}"); // prints 4950
}
```

Then:
1. Run `cargo rustc --release -- --emit=asm` and grep the `.s` file in `target/release/deps/` for `4950` — constant inlined, loop gone.
2. Change `const` to `let` and re-check. Release may still fold (LLVM is clever), but in `cargo run` (debug) the loop now appears.
3. Bonus: `const N: usize = { let x = 5; x };` works. `const N: usize = some_fn();` with a regular `fn` fails. Make it `const fn` — works. `const fn` is the opt-in for "this function may run at compile time."

## Key takeaways
- Rust pushes an unusual amount of work to compile time: types, borrows, lifetimes, generics, traits, macros, and `const` evaluation all happen before the binary runs.
- Runtime in Rust is mostly: heap allocation, I/O, `dyn` vtable dispatch, and the small family of runtime borrow types (`RefCell`, `Mutex`).
- Generics (monomorphized) = compile-time dispatch, bigger binary, faster calls. `dyn Trait` = runtime dispatch via vtable, smaller binary, one indirect call.
- Array lengths, `const`s, and macro format strings must be known at compile time. Need runtime sizing? `Vec`. Need runtime polymorphism? `dyn`.
- `const fn` is the opt-in that lets your own functions participate in compile-time evaluation.
