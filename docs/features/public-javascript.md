# Public JavaScript

**What it does.** It finds keys and source maps in the JavaScript that your site
sends to everyone.

**Everyday example.** Writing your PIN on a flyer, in very small letters.

**How it works inside.** `crates/web/src/javascript.rs` reads up to 20 scripts
of your own site and the scripts inside the pages. It looks for keys with a
fixed form (AWS, GitHub, GitLab, Stripe, Slack, SendGrid, AI services, private
keys and database addresses). It shows the kind of key and the file, never the
key.

**How to use it.** `ferrobreach scan NAME --only javascript`

**What it can't do.** It does not test if a key works. It misses passwords
without a fixed form, and scripts that load only after a click.
