# Weak packages

**What it does.** It compares the packages of your app with the public lists of
known weaknesses. What attackers use today comes first.

**Everyday example.** A car maker calls back cars with bad brakes. You look up
the number of your car in the list. If people already had accidents, you go to
the garage today and not next month.

**How it works inside.** `crates/code/src/packages.rs` reads the lock files. They
say exactly which versions you use, also the packages of your packages.

| Technology | Files |
| --- | --- |
| JavaScript | `package-lock.json`, `npm-shrinkwrap.json`, `yarn.lock`, `pnpm-lock.yaml`, `bun.lock` |
| Ruby | `Gemfile.lock` |
| PHP | `composer.lock` |
| Python | `poetry.lock`, `uv.lock`, `pdm.lock`, `Pipfile.lock`, `requirements*.txt` |
| Go, Rust | `go.mod`, `Cargo.lock` |
| Java, .NET | `gradle.lockfile`, `pom.xml`, `packages.lock.json` |

The lists are [OSV](https://osv.dev) and the
[CISA list](https://www.cisa.gov/known-exploited-vulnerabilities-catalog) of
weaknesses that are used in real attacks. The tool downloads the **whole** list
and compares on your computer. So nobody learns which packages you use.

| Check | Meaning | Severity |
| --- | --- | --- |
| `package-harmful` | The package was made to attack people | Critical |
| `package-attacked` | Attackers use the weakness today | Critical |
| `package-serious` | The list says high or critical | High |
| `package-weak` | Everything else, and packages that only developers use | Medium |

**How to use it.** `ferrobreach scan NAME --only packages`. With `--offline` it
uses the saved lists, if they are at most 7 days old. The JavaScript list is the
biggest: about 230 MB to download, once a day.

**What it can't do.** It does not know if your app really uses the weak part of a
package. Nobody knows the weaknesses that nobody has found yet. Without a lock
file it says "not checked". `pom.xml` names only the packages you chose yourself.
