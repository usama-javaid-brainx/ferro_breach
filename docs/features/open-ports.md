# Open ports

**What it does.** It finds databases, SSH and admin ports that answer from
outside. It proves it when a Redis database has no password.

**Everyday example.** Walking around a house and looking which doors are open,
without going in.

**How it works inside.** `crates/web/src/ports.rs` tries 33 well-known ports.
If a port answers, it hangs up. Ports without a known use are asked for a
website, and then for Redis with `PING`, a question that changes nothing.

**How to use it.** `ferrobreach scan NAME --only ports`. Add `--ports 443,8080`
to look at fewer ports. It can only make the list of your scope file smaller.

**What it can't do.** It does not try all 65,535 ports. An open port shows the
usual service for that number, not what really runs there. On your own computer
the database and admin checks do not apply, because nobody outside can reach it.
