# Scope gate

**What it does.** It refuses every website, code folder, image and AWS account that is not in
`scope.toml`, and everything after the last day of the permission.

**Everyday example.** A cinema. Only the ticket office can print a ticket, and
nobody enters the room without one.

**How it works inside.** `crates/core/src/scope.rs` is the ticket office. It
reads the file, compares names exactly, and gives back an `AllowedHost` or an
`AllowedAccount`. The fields of these tickets are private, so no other code can
make one. Every check asks for a ticket, so code that skips the gate does
not compile. One test proves this.

The gate also refuses a file with a mistake: a misspelled word, a `*`, a whole
network, a web address instead of a name, or the same host twice.

For code it gives an `AllowedFolder`, and for a Docker image an `AllowedImage`:

```toml
code = ["../my-shop"]
skip_code = ["old-website"]
images = ["my-shop:latest"]
```

The optional line `ports = [443, 8080]` allows only these ports of a target.

**How to use it.** Run `ferrobreach init`, then `ferrobreach check NAME`.

**What it can't do.** It can't know if your permission is real. A name
that points into a private network is refused when the scan starts.
