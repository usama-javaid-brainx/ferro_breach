# Proven, possible and not checked

**What it does.** It says how sure each result is, and what was not tested.

**Everyday example.** A doctor who says "I did not test your eyes" is better
than one who says "you are healthy".

**How it works inside.** `crates/core/src/results.rs` has four results:

| Result | Meaning |
| --- | --- |
| Problem, proven or possible | The tool saw it, or has a good reason to think so |
| Passed | The check ran and found nothing |
| Not checked | It could not run, for example because of an error or a firewall |
| Does not apply | It makes no sense here, such as a certificate without HTTPS |

Every chosen check must leave a result. If one leaves nothing, the tool writes
"not checked" for it.

**How to use it.** Read the part NOT CHECKED of every scan.

**What it can't do.** "Passed" is not "secure". It means only that this check
found nothing.
