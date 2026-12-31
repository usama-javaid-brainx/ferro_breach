# Secret hiding

**What it does.** Passwords and keys never reach the screen, the log or a
report. You see `[hidden]` instead.

**Everyday example.** A bank letter shows only that you have a card, not its
code.

**How it works inside.** `crates/core/src/secret.rs` has two parts. `Secret`
is a box: printing the box prints `[hidden]`. `safe_pair` looks at the name of
a value, such as `password`, and hides the value.

**How to use it.** It is always on.

**What it can't do.** A secret with an innocent name, such as `note`, is not
recognised by its name.
