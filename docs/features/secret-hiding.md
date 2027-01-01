# Secret hiding

**What it does.** Passwords and keys never reach the screen, the log or a
report. You see `[hidden]` instead.

**Everyday example.** A bank letter shows only that you have a card, not its
code.

**How it works inside.** `crates/core/src/secret.rs` has three parts. `Secret`
is a box: printing the box prints `[hidden]`. `safe_pair` looks at the name of
a value, such as `password`, and hides the value. `safe_target` removes a
password from a web address that you typed, such as `https://me:1234@site`.

**How to use it.** It is always on.

**What it can't do.** A secret with an innocent name, such as `note`, is not
recognised by its name.
