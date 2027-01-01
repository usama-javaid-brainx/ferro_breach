# Test levels

**What it does.** Each target has a level that says how far a test may go.

| Level | Allows | Used from |
| --- | --- | --- |
| `look` | Normal requests and read-only AWS calls | App M2 |
| `active` | Also test attacks that stop at proof | App M6 |
| `fix` | Also changes, one at a time, after your yes | AWS M5 |

**Everyday example.** A house inspector may look at the lock, try the lock, or
change the lock. You decide which one.

**How it works inside.** `Level` in `scope.rs` is a list in order, so Rust can
compare two levels. Without a level in the file, the answer is `look`. A ticket
carries only the level that was asked for, even if the file allows more.

**How to use it.** Write `level = "active"` in `scope.toml`. Ask with
`ferrobreach check NAME --level active`.

**What it can't do.** In App M1 the levels are only checked. No test uses them yet.
