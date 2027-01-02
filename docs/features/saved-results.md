# Saved results

**What it does.** It keeps all results on your computer and gives each problem a
number that never changes.

**Everyday example.** A repair shop writes a number on your bicycle, so nobody
mixes it up with another one.

**How it works inside.** `crates/core/src/store.rs` writes one SQLite file,
`.ferrobreach/results.db`. Only your user can open it. It holds places and what
was seen, never a password or the content of a file. If a problem comes back, it
has the same number as before.

**How to use it.** It happens by itself. `ferrobreach delete my-lab` removes
everything about one target.

**What it can't do.** The file is private, but not encrypted. Turn on the disk
encryption of your computer (FileVault on a Mac).
