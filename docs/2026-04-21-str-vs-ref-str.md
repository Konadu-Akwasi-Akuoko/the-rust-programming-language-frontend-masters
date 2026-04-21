# `str` vs `&str` in Rust

Date: 2026-04-21
Topic: primitives

## Question
In Rust what is the difference between `&str` and normal `str`?

## Answer

**Mental model:** `str` is the *thing* (a run of UTF-8 bytes somewhere in memory). `&str` is a *handle* to it (a pointer + length). You almost never touch `str` directly — you work through `&str`.

### Why you can't have a bare `str`

Rust needs a variable's size at compile time to put it on the stack. `str` is **unsized** (`!Sized`) — it's just "some UTF-8 bytes, length unknown until runtime."

```rust
// Won't compile — the compiler doesn't know how big `s` is.
// let s: str = *"hello";

// This works — &str is a fixed-size fat pointer (16 bytes on 64-bit).
let s: &str = "hello";
```

### Memory layout

```
stack                      read-only data segment (.rodata)
┌────────────────────┐     ┌─────────────────────────┐
│ s: &str            │     │ h  e  l  l  o           │
│ ┌──────────────┐   │     │ 0x48 0x65 0x6c 0x6c 0x6f│
│ │ ptr ─────────┼───┼────▶│                         │
│ │ len: 5       │   │     └─────────────────────────┘
│ └──────────────┘   │
└────────────────────┘
  16 bytes (on 64-bit)       variable-sized, not on stack
```

`&str` is a **fat pointer** — `ptr + len`. A normal `&T` is just a pointer; `&str` and `&[T]` carry length metadata because the target is unsized.

### Analogy

- `str` = a bookshelf of unknown length in the library. You can't carry the shelf home.
- `&str` = an index card that says "shelf #3B, 5 books wide." Fixed-size handle; you pass *that* around.
- `String` = you bought your own shelf and stocked it yourself (owned, heap-allocated, growable).

### Contrast with TypeScript / Python

In TS or Python, `"hello"` is just *a string* — the runtime hides the pointer-vs-value distinction. Rust makes you pick:

| You want…                       | Type            | Lives where           |
|---------------------------------|-----------------|-----------------------|
| Borrow an existing string       | `&str`          | points anywhere       |
| Own a growable string           | `String`        | heap, you free it     |
| A string baked into the binary  | `&'static str`  | `.rodata` forever     |

A string literal `"hello"` has type `&'static str` — a borrow into the executable's read-only data, valid for the program's lifetime.

### Common pitfalls

1. **Indexing by integer:** `s[0]` doesn't compile. UTF-8 chars are variable-width; use `s.chars().nth(0)` or `s.as_bytes()[0]`.
2. **Returning `&str` from a function that builds a string locally:** the local `String` drops at function end, so the `&str` dangles. Return `String` instead.
3. **Thinking `&str` and `String` are interchangeable:** `String` *derefs* to `&str` (via `Deref`), so `&String` coerces to `&str` — but not the reverse.

### Try this

In `primitives/src/main.rs`:

```rust
fn main() {
    let literal: &str = "hello";            // &'static str, in .rodata
    let owned: String = String::from("hi"); // heap-allocated
    let borrowed: &str = &owned;            // String derefs to &str

    // Fat pointer is 16 bytes; thin pointer (&String) is 8.
    println!("size of &str    = {}", std::mem::size_of::<&str>());
    println!("size of &String = {}", std::mem::size_of::<&String>());
    println!("size of String  = {}", std::mem::size_of::<String>()); // 24: ptr+len+cap

    print_len(literal);
    print_len(borrowed);   // &String coerces to &str — no allocation
}

fn print_len(s: &str) {
    println!("{:?} has {} bytes", s, s.len());
}
```

Change `fn print_len(s: &str)` to `fn print_len(s: String)` and watch the compiler complain — that's the ownership vs. borrowing distinction biting.

## Key takeaways
- `str` is an **unsized** type (just UTF-8 bytes); you can't store it on the stack directly.
- `&str` is a **fat pointer** (ptr + len, 16 bytes on 64-bit) — a fixed-size handle to a `str`.
- String literals are `&'static str` — they live in the binary's read-only segment for the program's lifetime.
- `String` (owned, heap) derefs to `&str`, so `&String` coerces to `&str` — that's why functions idiomatically take `&str`, not `&String`.
