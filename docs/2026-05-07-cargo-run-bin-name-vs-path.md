# `cargo run --bin` takes a target name, not a file path

Date: 2026-05-07
Topic: cargo

## Question

Why is this not working?

```
cargo run --bin /Users/akwasikonaduakuoko/Projects/Rust/the-rust-programming-language/primitives/src/bin/integers.rs
```

```
error: no bin target named `/Users/.../integers.rs` in default-run packages
help: available bin targets:
    integers
    primitives
    type_anotations
```

## Answer

`--bin` takes a **target name**, not a path. Cargo derives the name from the filename in `src/bin/` (minus the `.rs`).

### Mental model — Cargo's target catalog

Cargo is a librarian, not a file system. On every build it scans your crate and registers each compilable artifact under a short name. `--bin` looks up that name; it never resolves paths.

```
primitives/                          Cargo's target catalog
├── Cargo.toml                       ┌──────────────────────────┐
├── src/                             │ bin targets:             │
│   ├── main.rs        ──────────────┤  • primitives            │
│   ├── lib.rs         ──► (lib)     │  • integers              │
│   └── bin/                         │  • type_anotations       │
│       ├── integers.rs ─────────────┤                          │
│       └── type_anotations.rs ──────┘                          │
                                     └──────────────────────────┘
```

### The fix

```bash
cargo run --bin integers
```

That's it. From anywhere inside the workspace — Cargo finds `Cargo.toml` by walking up.

### Why the error message is so blunt

Cargo does exact-string matching against registered target names. It doesn't try to map paths back to names because in larger setups the same file could belong to multiple targets. The "available bin targets" hint is the menu of valid names.

### Naming rules for `src/bin/`

| File path                        | Target name              |
|----------------------------------|--------------------------|
| `src/main.rs`                    | (the package name itself)|
| `src/bin/integers.rs`            | `integers`               |
| `src/bin/my-tool.rs`             | `my-tool` (hyphens kept) |
| `src/bin/foo/main.rs`            | `foo`                    |
| `src/bin/foo/other.rs`           | (not a target)           |

### Common pitfalls

- **Passing a path to `--bin`.** As above — it's a name, not a path.
- **Typos in filenames stick.** `type_anotations.rs` becomes target `type_anotations` (should be `type_annotations`, two n's). Rename the file and Cargo regenerates the target.
- **Forgetting `--bin` with multiple bins.** `cargo run` alone fails because Cargo doesn't know which to pick. Either pass `--bin <name>` or set `default-run = "primitives"` under `[package]` in `Cargo.toml`.
- **Hyphens vs underscores.** Cargo target names allow hyphens, but inside Rust source you can't `use my-tool;` — module paths require underscores. The bin-target naming and the module-path naming follow different rules.

### Contrast with other ecosystems

- **Node:** `node path/to/file.js` — paths are first-class because there's no project model.
- **Python:** `python -m my_package.cli` — module path, dotted, also a name not a file path.
- **Cargo:** target names, registered from a known directory layout (`src/main.rs`, `src/bin/*.rs`, `[[bin]]` in `Cargo.toml`).

Cargo is closer to Python's `-m` model: you address things by their registered name, not their location on disk.

### Try this

```bash
cd primitives

cargo build --bins                # build every bin target
cargo run --bin integers          # run one by name
cargo run --bin type_anotations   # run another

# From outside the package, pick it explicitly:
cd /
cargo run -p primitives --bin integers
```

Then rename `type_anotations.rs` → `type_annotations.rs` and re-run — the old target name disappears, the new one shows up automatically. No `Cargo.toml` edit required.

## Key takeaways

- `cargo run --bin <NAME>` — `<NAME>` is a target name, never a path.
- Files in `src/bin/*.rs` auto-register as bin targets named after the filename (without `.rs`).
- The error message lists every valid target name — read it as a menu.
- Multiple bins → either pass `--bin` every time or set `default-run` in `Cargo.toml`.
- From outside the package directory, use `-p <package>` to scope.
