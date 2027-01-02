# DNS

**What it does.** It finds names that point to nothing, names that answer but
are not in your scope file, and missing email protection (SPF and DMARC).

**Everyday example.** DNS is the phone book of the internet. An old entry with
your name and someone else's number is dangerous.

**How it works inside.** `crates/web/src/dns.rs` asks the DNS server of your
computer. It tries 24 common names such as `staging` and `old`. It never visits
a name that it found, because you gave no permission for it.

**How to use it.** `ferrobreach scan NAME --only dns`

**What it can't do.** It finds only common names, and it does not check DKIM,
because its name can't be guessed. A name that points to nothing is "possible":
a person must check if a stranger could take the place it points to. These
questions are not in the activity log, and your DNS server can see them.
