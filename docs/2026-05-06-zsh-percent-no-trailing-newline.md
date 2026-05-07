# The trailing `%` sign — zsh marking a missing newline

Date: 2026-05-06
Topic: shell

## Question
Running `cargo run --bin type_anotations` prints `1497.3656983449557%`. Where is that `%` sign coming from?

## Answer

Not from Rust. It's drawn by **zsh** when a program's stdout doesn't end with a newline.

### Cause
The code used `print!`, which (unlike `println!`) emits no trailing `\n`. After the program exits, the terminal cursor is sitting mid-line. Zsh detects this and draws a reverse-video `%` followed by a newline so its next prompt doesn't jam into your output.

```
program writes:    "1497.3656983449557"   (no \n)
zsh observes:      cursor not at column 0
zsh draws:         "%" + "\n"
prompt:            renders on a fresh line
```

Other shells:
| Shell | Behavior |
|---|---|
| zsh | reverse-video `%` (controlled by `PROMPT_EOL_MARK`) |
| fish | reverse-video `⏎` |
| bash | nothing — the prompt overlaps your output |

### Fix
```rust
println!("{}", value);          // adds \n
// or, equivalently
print!("{}\n", value);
// add formatting if you want fewer decimals
println!("{:.2}", value);       // 1497.37
```

`println!` is literally `print!` with a `\n` appended — no other difference.

### Proof it's shell-only, not in the program's output
Pipe the output through `xxd` and check the bytes:
```bash
cargo run --bin type_anotations | xxd | tail -2
```
The bytes end with the digits — no `%` is present. Zsh injects the marker only when writing directly to the terminal, never into pipes or redirected files.

### Pitfalls
| Symptom | Cause |
|---|---|
| `%` at end of zsh output | Missing trailing `\n`. Use `println!`. |
| Prompt visually merges with output in bash | Same cause; bash doesn't warn. |
| `%` somehow ends up in a file | It won't. Marker is terminal-only. If you see it in a file, the program literally wrote it. |
| Want to disable the marker | `unsetopt PROMPT_CR PROMPT_SP` in `~/.zshrc`. Generally not recommended — the marker is a useful signal that a program forgot a newline. |

## Key takeaways
- The `%` is from zsh, not Rust. It marks "previous command did not end with a newline."
- `print!` writes exactly what you tell it. `println!` adds `\n` for you.
- The marker is drawn to the terminal only — it never appears in pipes or files.
- If you're printing for human consumption, default to `println!`.
