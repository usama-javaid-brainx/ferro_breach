# Practice lab

**What it does.** One command starts six practice apps on your computer: a
weak site, its repaired copy, a site with weak HTTPS, an open database, a pretend AWS account and
OWASP Juice Shop.

**Everyday example.** A driving school's own parking lot.

**How it works inside.** `lab/compose.yaml` tells Docker what to start. Every
address begins with `127.0.0.1`, which means only this computer. The repaired
copy matters as much as the weak one: a good scanner stays quiet about it.

**How to use it.** See [lab/README.md](../../lab/README.md).

**What it can't do.** It can't show a good public certificate or real DNS. The
automatic tests build small ones for that.
