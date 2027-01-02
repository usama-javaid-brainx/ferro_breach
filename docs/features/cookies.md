# Cookies

**What it does.** It finds login cookies without Secure, HttpOnly or SameSite.

**Everyday example.** A login cookie is the wristband of a hotel. Whoever
has it, is the guest.

**How it works inside.** `crates/web/src/pages.rs` opens the home page and up to
nine links. It judges only cookies with names such as `session` or `auth_token`.
A cookie for the language or the colours is no alarm. Values are never shown.

**How to use it.** `ferrobreach scan NAME --only cookies`

**What it can't do.** Many sites send the login cookie only after you log in.
Then the result is "not checked". Logging in comes with App M6.
