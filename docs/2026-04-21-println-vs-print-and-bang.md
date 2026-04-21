# `println!` vs `print!`, and what the `!` means

Date: 2026-04-21
Topic: macros

## Question
`println` vs `print`? And what does the `!` mark do?

## Answer

### `print!` vs `println!`

Both are **macros** that write formatted text to stdout. The only difference: `println!` appends a newline; `print!` does not. Parallel pair for stderr: `eprint!` / `eprintln!`.

```rust
fn main() {
    print!("loading");
    print!(".");
    print!(".");
    print!(".");
    println!(" done");      // writes " done\n"

    println!("next line");

    eprintln!("warning: low disk");  // goes to stderr, not stdout
}
```

Output:
```
loading... done
next line
warning: low disk
```

#### Pitfall: `print!` may not appear immediately

Stdout is line-buffered in a terminal. `print!("loading")` can sit in a buffer until a newline (or program exit). If you need a progress dot to show up *now*, flush manually:

```rust
use std::io::{self, Write};

print!("loading... ");
io::stdout().flush().unwrap();
// ...work...
println!("done");
```

`println!` doesn't need this — the newline triggers the flush.

### What the `!` means

`!` marks a **macro invocation**, not a function call.

- A **function** is like a kitchen appliance: built once, fixed shape, fixed inputs.
- A **macro** is like a stencil: at compile time it stamps out new code tailored to each call site. The `!` is the "stencil, not appliance" marker.

#### Why `println` must be a macro

Rust functions need a fixed number of arguments with known types. `println!` doesn't:

```rust
println!("hello");                                     // 0 extra args
println!("x = {}", 42);                                // 1 arg, i32
println!("{} and {}", "hi", 3.14);                     // 2 args, mixed types
println!("{name} is {age}", name = "Ada", age = 37);   // named
```

Variable arity and variable types — no function can express that. The macro parses the format string **at compile time**, counts holes (`{}`), matches them to argument types, and expands into straight-line formatting code. Type mismatch → compile error, not a runtime surprise (unlike C's `printf` or Python's `%`).

```
Source:   println!("{} + {} = {}", 2, 3, 5);
             │
             ▼  macro expansion (compile time)
Expanded: let args = format_args!("{} + {} = {}", 2, 3, 5);
          std::io::_print(args);
             │
             ▼  compiled like any other Rust code
Binary:   machine code that calls the formatter
```

#### Other common `!` macros

| Macro | Purpose |
|---|---|
| `vec![1, 2, 3]` | Builds a `Vec` — variadic |
| `format!("{}-{}", a, b)` | Returns a `String` instead of printing |
| `assert!(x > 0)` | Captures the source expression for the panic message |
| `dbg!(expr)` | Prints `file:line expr = value`, returns the value |
| `todo!()` / `unimplemented!()` | Compile-passing placeholder that panics if hit |

### Contrast with other languages

- **Python / JS**: `print(...)` is a variadic function because both languages are dynamic — the runtime sorts out types. Rust is static, so variadic formatting moves to compile time via macros.
- **C**: `printf` looks like a function but relies on compiler-specific checks for the format string. Rust's macro makes that check part of the language, not a linter plugin.
- **Go**: `fmt.Println` uses runtime reflection (`interface{}`). Rust's macro avoids reflection entirely by generating per-call-site code.

### Try this

In `primitives/src/main.rs`:

```rust
fn main() {
    let x = 5;
    let y = dbg!(x * 2) + 1;   // prints "[src/main.rs:3] x * 2 = 10"
    println!("y = {y}");
}
```

Then try `println!("{} + {}", 2);` — the missing argument is a **compile-time** error, proving the macro inspected the format string at compile time.

## Key takeaways
- `print!` / `println!` differ only in the trailing newline; `eprint!` / `eprintln!` are the stderr pair.
- `print!` may buffer — call `io::stdout().flush()` if you need output to appear immediately.
- `!` = macro invocation. Macros are compile-time code generators, not function calls.
- `println!` *has* to be a macro because Rust functions can't be variadic with mixed argument types.
- Format-string holes (`{}`) are validated at compile time — type mismatches fail to build.
- `dbg!` is a great learning tool: logs expression source + value with zero restructuring.
