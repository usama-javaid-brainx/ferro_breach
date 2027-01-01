# Scope gate

**What it does.** It refuses every website and AWS account that is not in
`scope.toml`, and everything after the last day of the permission.

**Everyday example.** A cinema. Only the ticket office can print a ticket, and
nobody enters the room without one.

**How it works inside.** `crates/core/src/scope.rs` is the ticket office. It
reads the file, compares names exactly, and gives back an `AllowedHost` or an
`AllowedAccount`. The fields of these tickets are private, so no other code can
make one. Every check will ask for a ticket, so code that skips the gate does
not compile. One test proves this.

The gate also refuses a file with a mistake: a misspelled word, a `*`, a whole
network, a web address instead of a name, or the same host twice.

**How to use it.** Run `ferrobreach init`, then `ferrobreach check NAME`.

**What it can't do.** It can't know if your permission is real. It also trusts
names: if someone changes where a name points, the gate does not notice.
