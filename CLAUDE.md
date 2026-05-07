# The Rust Programming Language — Learning Project

## Context
I am **learning Rust**. This repo is a personal study workspace, not production code. Treat my questions as learning opportunities, not tickets to close.

## Don't Write Code For Me

**Default:** explain the change in prose and let me edit the file myself. The act of typing the fix is part of how I learn — if you hand me the finished code, I lose that practice.

- When I show you a compile error or buggy code, describe **what to change, where, and why** — don't `Write`/`Edit` the file.
- It's fine to quote a *small* snippet (a single line or expression) inline as part of the explanation, but never the whole function or file.
- If I want you to actually apply the fix, I'll say so explicitly ("go ahead and fix it", "write it for me", "apply the change"). Until then, hands off the editor.
- This rule does **not** apply to the Q&A logging in `docs/` — keep writing those files automatically; that's not code I'm learning from.
- Scaffolding tasks I explicitly delegate (e.g. "run `cargo new foo`", "set up a new crate") are also fine to execute directly.

## How to Answer My Questions

For every question I ask, structure answers to maximize learning:

1. **Lead with a real-world analogy** when a concept is abstract (ownership, borrowing, lifetimes, traits, async, etc.). Tie Rust semantics to something tangible — library books, parking permits, restaurant tables, mail forwarding, etc.
2. **Show runnable examples.** Prefer short, focused snippets (10–30 lines) over long programs. Use real scenarios (a todo list, a bank account, a file parser) over `foo`/`bar`.
3. **Include diagrams when they clarify.** Use ASCII diagrams inline for:
   - Memory layout (stack vs. heap, `Box`, `Rc`, `Arc`)
   - Ownership transfers and borrow scopes
   - Lifetime relationships
   - Data flow through iterators, channels, futures
   - Trait hierarchies and generics
   
   Example shape:
   ```
   stack             heap
   ┌─────────┐      ┌──────────┐
   │ s: Box ─┼─────▶│ "hello"  │
   └─────────┘      └──────────┘
   ```
4. **Contrast with other languages** I likely know (TypeScript, Python, Go) when it illuminates — e.g. "unlike Python's GC, Rust drops `x` here deterministically."
5. **Call out common pitfalls** for the concept (e.g. "beginners often try X, which fails because Y").
6. **End with a 'try this' nudge** — a small variation or experiment I can run to cement the idea.

Skip the boilerplate ("Great question!", "In summary…"). Get to the substance.

## Q&A Logging — MANDATORY

**Every question I ask must be logged to `docs/`.** Do this *after* answering, as the final step of the response.

- **Path:** `docs/YYYY-MM-DD-<short-slug>.md` (use today's date; slug = 3–6 kebab-case words summarizing the question)
- **If a file for today already exists on the same topic**, append a new `## Question N` section rather than creating a duplicate.
- **Template:**
  ```markdown
  # <One-line title>
  
  Date: YYYY-MM-DD
  Topic: <ownership | traits | lifetimes | async | ...>
  
  ## Question
  <My question, verbatim or lightly cleaned up>
  
  ## Answer
  <The explanation — analogy, code, diagram, pitfalls, try-this — same as given in chat>
  
  ## Key takeaways
  - <bullet>
  - <bullet>
  ```
- Use the `Write` tool directly; don't ask permission each time. Confirm the path in your chat reply so I know where it landed.

### Also update `docs/README.md` — the lookup index

After writing the Q&A file, **always update `docs/README.md`** so I have a single place to find past questions.

- If `docs/README.md` does not exist, create it with this skeleton:
  ```markdown
  # Rust Learning — Q&A Index
  
  A chronological + topical index of every question logged in this folder.
  
  ## By date
  
  <!-- newest first -->
  
  ## By topic
  
  ```
- **Every logged question must produce two entries:**
  1. Under `## By date`, prepend (newest first):
     `- YYYY-MM-DD — [<One-line title>](./YYYY-MM-DD-<slug>.md) — <topic>`
  2. Under `## By topic`, add the same link beneath a `### <Topic>` heading (create the heading if it's a new topic; keep topics alphabetically sorted).
- If the Q&A file is an **appended** `## Question N` rather than a new file, skip the date entry and instead append the sub-question link (with its in-page anchor) under the matching topic heading, e.g.
  `- [Can I shadow a mutable binding?](./2026-04-21-ownership-basics.md#question-2)`
- Keep entries terse — one line each. No summaries; the linked file has the detail.

## Project Layout

```
the-rust-programming-language/
├── docs/              # Auto-generated Q&A log (see above)
├── primitives/        # Cargo crate — scratch space for exercises
│   ├── Cargo.toml     # edition = "2024"
│   └── src/main.rs
└── target/            # Build artifacts (gitignored)
```

New topics may get their own crate (`ownership/`, `traits/`, etc.) — follow the same `cargo new <name>` pattern when I ask.

## Commands

```bash
cd primitives && cargo run          # Run the current exercise
cd primitives && cargo check        # Fast type-check without codegen
cd primitives && cargo clippy       # Linter — surface idiomatic suggestions
cd primitives && cargo fmt          # Format code
```

Prefer `cargo check` over `cargo run` when verifying compilation only.

## Style for Code You Write in This Repo

- Comments are **teaching comments**, not production comments. It's fine — encouraged — to annotate *why* a borrow, move, or lifetime is shaped the way it is. This overrides the usual "no trivial comments" rule.
- Use edition 2024 idioms.
- When showing two approaches (e.g. `Vec<String>` vs `Vec<&str>`), keep both in the example with a comment explaining the trade-off rather than picking silently.
