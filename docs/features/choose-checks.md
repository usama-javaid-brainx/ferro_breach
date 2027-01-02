# Choose checks

**What it does.** You run all checks, or only some.

**Everyday example.** Asking the garage to look only at the brakes today.

**How it works inside.** Each check is one small file in `checks/`, with its
name, group, severity, reason and fix. `crates/core/src/checklist.rs` chooses.

**How to use it.**

```sh
ferrobreach checks                                # the whole list
ferrobreach scan my-lab --only cookies,old-tls    # groups or names
ferrobreach scan my-lab --skip dns
ferrobreach scan my-lab --severity high           # high and critical
```

**What it can't do.** It does not guess. A misspelled name stops the scan.
Checks that you leave out are shown as "not checked", never as passed.
