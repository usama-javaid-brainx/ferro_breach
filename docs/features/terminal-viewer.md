# Terminal viewer

**What it does.** It shows the results as a screen in the terminal: bars, a list
with filters, and the whole fix.

**Everyday example.** The board at a railway station, in your terminal.

**How it works inside.** `crates/app/src/view.rs` draws with the library
`ratatui`. It reads the saved results, so it works offline. Hidden codes in the
text of a scanned site are removed first.

**How to use it.** `ferrobreach view`. The keys are at the bottom of the screen.

**What it can't do.** It can't start a scan. In a file or on a build server it
prints a simple list.
