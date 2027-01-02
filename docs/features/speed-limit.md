# Speed limit

**What it does.** At most five requests a second go to one host.

**Everyday example.** Knocking on a door. One knock is polite. Fifty a second
breaks the door.

**How it works inside.** `crates/core/src/speed.rs` gives each host one turn
every 200 milliseconds, using the `governor` library. Requests are spread
evenly, so five can't leave together. Two hosts do not slow each other.

**How to use it.** It is always on. There is no setting. If a server answers "slow
down" (status 429, or 503 with Retry-After), the scan of that host stops.

**What it can't do.** Two copies of the tool running together do not know about
each other.
