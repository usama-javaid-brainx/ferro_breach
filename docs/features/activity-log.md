# Activity log

**What it does.** It writes down what the tool did, when, to what, and the
result. Refused questions are written down too.

**Everyday example.** The visitor book at a reception.

**How it works inside.** `crates/core/src/activity.rs` saves lines in
`.ferrobreach/activity.db`, a SQLite file. On Mac and Linux only your own user
can open the folder. If the log can't be written, the check stops.

**How to use it.** `ferrobreach log`, or `ferrobreach log --last 50`. Times are
in UTC, the same time everywhere.

**What it can't do.** You can edit or delete the file, so it is a memory aid
and not proof for a court. A question is not logged when `scope.toml` itself
can't be read.
