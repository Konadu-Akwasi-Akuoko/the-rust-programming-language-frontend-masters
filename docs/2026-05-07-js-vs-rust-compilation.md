# JS vs Rust — compilation, JIT, bytecode, and machine code

Date: 2026-05-07
Topic: compilation-model

## Question

Comparing Rust to JS — does JS compile before it runs, or does it just do JIT compilation?

## Answer

Both, actually. The distinction matters.

### Analogy — the meal-prep kitchen

- **Rust** is a restaurant that does *all* prep before service. Every cut, sauce, and sear is finalized at build time. When the customer (CPU) arrives, the dish is plated instantly. No improvisation, no surprises — but the prep day is long.
- **JavaScript (V8)** is a food truck that opens immediately with a basic menu (bytecode), watches what people order most, and *gradually* re-engineers those popular dishes into a faster, optimized version (machine code). If a customer suddenly orders something off-pattern, the optimized recipe gets thrown out (deopt) and the truck falls back to the basic menu.

Rust pays once at build time. JS pays continuously at run time, but starts serving sooner.

### V8's actual pipeline

```
Source (.js)
   │
   ▼
 Parser ──────► AST
                 │
                 ▼
            Ignition  (interpreter)
                 │   compiles AST → bytecode, executes immediately
                 ▼
           Bytecode ── runs ──► program output
                 │
                 │ "this function ran 10,000 times"
                 ▼
           TurboFan  (optimizing JIT)
                 │   speculatively compiles hot paths → machine code
                 ▼
        Machine code ── runs ──► program output (faster)
                 │
                 │ assumption violated (e.g. expected i32, got string)
                 ▼
           Deopt back to bytecode
```

So JS *does* compile before it runs — but only to **bytecode**, not native machine code. The native step is deferred and speculative.

### Rust's pipeline (for contrast)

```
Source (.rs)
   │
   ▼
 rustc ──► MIR ──► LLVM IR ──► Machine code (.exe / ELF / Mach-O)
                                    │
                                    ▼
                                  CPU runs it directly
```

No VM. No bytecode. No warmup. The optimizer sees *all* of your types, lifetimes, and call sites at build time, so it can inline, devirtualize, and elide bounds checks aggressively — with zero runtime cost.

### Side-by-side

| Aspect            | Rust                                      | JavaScript (V8)                                       |
|-------------------|-------------------------------------------|-------------------------------------------------------|
| Compilation       | Full AOT to native machine code           | Bytecode AOT + JIT for hot paths                      |
| Type checking     | Compile time, strict                      | Runtime (dynamic typing)                              |
| Optimization      | Build time, whole program                 | Run time, speculative on observed types               |
| Startup           | Instant (binary already native)           | Small ramp-up while JIT warms up                      |
| Peak performance  | Predictable, consistent                   | Can approach native after warmup; GC + deopt jitter   |
| Distribution unit | Per-architecture binary                   | Source text (portable everywhere V8 runs)             |

### Bytecode vs machine code

This was the natural follow-up. Two layers, two purposes:

- **Machine code** is the final form — binary instructions the CPU executes directly. Architecture-specific (x86_64, ARM64, …). Nothing sits between it and the silicon.
- **Bytecode** is an intermediate representation designed for a *virtual machine* (V8's Ignition, the JVM, CPython). Lower level than source, but not tied to any CPU.

```
Source code  ──►  Bytecode  ──►  Machine code
   (JS)         (V8 IR)        (your CPU)

Source code  ──────────────►  Machine code
   (Rust)                       (x86 / ARM / …)
```

The trade-off is **portability vs performance**:

- Bytecode runs anywhere the VM runs — compile once, ship the same artifact.
- Machine code runs only on its target architecture, but has zero interpretation overhead.

V8 uses *both* because bytecode lets it start executing immediately (fast startup), and JIT-compiling everything upfront would make startup slow. Only the hot paths earn the cost of native compilation.

Rust skips the middle entirely. LLVM does heavy optimization at build time and emits a per-architecture binary. The build step is expensive; the runtime is as fast as the hardware allows.

### Common pitfalls / mental-model traps

- **"JS isn't compiled."** It is — just to bytecode, not machine code. The "interpreted vs compiled" dichotomy is folklore from the 1990s.
- **JS microbenchmarks lie.** They usually measure *post-warmup* JIT performance. Real workloads have cold starts, deopts, and GC pauses that don't show up in tight loops.
- **"Rust's compile times are slow because it's compiled."** Partly true, but the bigger reason is that Rust does *whole-program type checking, borrow checking, and LLVM optimization* — JS skips all three.
- **Confusing AST with bytecode.** The AST is a tree mirroring source structure. Bytecode is a flat instruction stream for a virtual CPU — much closer to machine code in shape.

### Try this

Run the same hot loop in Rust (`cargo run --release`) and Node, time both, and watch the gap:

```rust
// primitives/src/main.rs
fn main() {
    let mut sum: u64 = 0;
    for i in 0..100_000_000 {
        sum = sum.wrapping_add(i);
    }
    println!("{sum}");
}
```

```js
// hot.js
let sum = 0n;
for (let i = 0n; i < 100_000_000n; i++) sum += i;
console.log(sum);
```

Then change the JS loop to `let sum = 0;` (Number, not BigInt) and re-run — V8 will JIT it to something close to native and the gap will shrink dramatically. That shrinking is TurboFan kicking in.

## Key takeaways

- JS *does* compile before running — to **bytecode**, executed by V8's Ignition interpreter.
- **JIT** (TurboFan) layers on top, recompiling hot paths to native machine code based on observed types. Wrong guesses trigger **deopt** back to bytecode.
- **Bytecode** = portable, VM-targeted IR. **Machine code** = CPU-native, architecture-specific.
- Rust skips bytecode entirely: source → LLVM → native binary. No VM, no warmup, no speculative deopt.
- Rust trades long build times for predictable runtime performance; JS trades runtime jitter for instant startup and source-level portability.
