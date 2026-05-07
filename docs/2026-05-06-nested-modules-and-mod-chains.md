# Nested modules — chaining `mod` declarations through a tree

Date: 2026-05-06
Topic: modules

## Question
Can `main` call `mod b`, which calls `mod c`, which calls `mod d`, without declaring `b`, `c`, and `d` all in `main.rs`?

## Answer

Yes. `mod` declarations chain — each module declares its own children. `main.rs` only needs to declare the **first** link.

**Analogy:** `mod` declarations are introductions at a party. `main.rs` introduces you to `b`. `b` introduces you to `c`. `c` introduces you to `d`. You don't need a master guest list at the door — just one introduction at each step.

### File layout (edition 2024)
```
src/
├── main.rs        declares: mod b;
├── b.rs           declares: mod c;
├── b/
│   ├── c.rs       declares: mod d;
│   └── c/
│       └── d.rs   leaf
```
A module declared in `foo.rs` looks for children inside `foo/` next to it.

### Code
```rust
// src/main.rs
mod b;

fn main() { b::do_b(); }
```
```rust
// src/b.rs
mod c;

pub fn do_b() {
    println!("b");
    c::do_c();
}
```
```rust
// src/b/c.rs
mod d;

pub fn do_c() {
    println!("c");
    d::do_d();
}
```
```rust
// src/b/c/d.rs
pub fn do_d() { println!("d"); }
```

### Module tree
```
crate root (main.rs)
└── mod b          declared in main.rs
    └── mod c      declared in b.rs   (not in main.rs)
        └── mod d  declared in c.rs   (not in main.rs)
```
The compiler walks the tree top-down. Each `mod foo;` triggers a recursive descent. `main.rs` doesn't need to know about `c` or `d`.

### Two visibility decisions
1. **The `mod` declaration**: `mod c;` keeps `c` private to `b`; `pub mod c;` exposes it. In the example above, `mod c;` is fine because nobody outside `b` needs to say `b::c::...`.
2. **Items inside the module**: `fn` is private by default. `pub fn` is required for the parent module to call it. Children always see the parent's items; parents see only `pub` items of children.

If `do_c` is not `pub`, you get `error[E0603]: function 'do_c' is private`.

For "visible to my parent only," use `pub(super) fn do_c()`.

### Contrast with TypeScript / Python
| Job | TS / Python | Rust |
|---|---|---|
| Add the file to the program | implicit via `import` | `mod foo;` somewhere in the chain |
| Bring a name into local scope | `import { x } from ...` | `use path::to::x;` |

In Rust those are two separate concepts. That's why files often contain `mod foo;` *and* `use foo::Bar;` near each other.

### Pitfalls
| Symptom | Cause |
|---|---|
| `file not found for module` | `mod foo;` declared but no `foo.rs` or `foo/mod.rs` next to the parent file. |
| `function ... is private` | Item needs `pub` / `pub(crate)` / `pub(super)`. |
| `module ... is private` | The `mod` declaration itself needs `pub`. |
| Wrong nesting — `c.rs` placed at `src/c.rs` instead of `src/b/c.rs` | `b`'s children must live in `src/b/`. Each module's children sit in a directory matching its name. |
| Whole chain silently absent | Forgot `mod b;` in `main.rs`. The chain isn't part of the crate; cargo doesn't warn. |
| Path is `crate::d` instead of `crate::b::c::d` | `mod d;` was declared at the wrong level (e.g. in `main.rs` instead of `c.rs`). The `mod` site determines tree position. |

### Try this
1. Build the chain, run `cargo run`, see `b`/`c`/`d` print in order.
2. Remove `pub` from `d::do_d` — read the privacy error.
3. Remove `mod c;` from `b.rs` — read the file-not-found error.
4. Move `b/c.rs` to `src/c.rs` — see how Rust complains about the missing child file in `b/`.
5. Declare `mod c;` in `main.rs` instead of `b.rs` — observe that the path changes to `crate::c::...`.

Each broken state teaches a different rule about the tree.

## Key takeaways
- `mod` declarations chain — each module declares its own children.
- The crate root must declare the first link; nothing else is auto-included.
- A module declared in `foo.rs` looks for children in `foo/` next to it.
- Two visibility knobs: the `mod` declaration (controls who can name the module) and items inside (controls what's callable).
- Items are private to their module by default; `pub` exposes them to the parent. Children always see parent items.
- `mod` builds the tree; `use` is only a name shortcut. They are separate concepts in Rust, unlike `import` in TS/Python.
