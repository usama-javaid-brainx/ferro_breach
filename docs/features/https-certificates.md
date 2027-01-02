# HTTPS and certificates

**What it does.** It finds sites without HTTPS, HTTP that does not go to HTTPS,
bad certificates, certificates that end soon, and old TLS versions.

**Everyday example.** HTTPS is a closed envelope. The certificate is the
passport of the person who receives it: right name, not expired, real office.

**How it works inside.** `crates/web/src/https.rs` checks the certificate with
`rustls` and the authorities that browsers trust. Modern libraries refuse to
speak TLS 1.0, so the tool writes the first message by itself, reads the first
answer and hangs up. "Ends soon" means the last fifth of its life, at most 30
days, because some certificates live only six days.

**How to use it.** `ferrobreach scan NAME --only https`

**What it can't do.** It does not check single ciphers, or if a certificate was
called back (revoked).
