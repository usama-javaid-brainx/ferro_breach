# Reports

**What it does.** It writes the results to a file: a page for the browser, or
CSV, JSON and SARIF for other programs.

**Everyday example.** The same X-ray, once for you and once for the doctor.

**How it works inside.** `crates/app/src/report.rs` fills the page in
`crates/app/templates`. Text from a scanned site is only shown, never run. The
page also tells the browser to accept only its own script, and it loads nothing
from the internet. Only your user can open the file.

**How to use it.** `ferrobreach report --open`, or `--format csv`.

**What it can't do.** SARIF was made for files of code. Our problems have web
addresses, so a tool such as GitHub may list them without a link to a file.
