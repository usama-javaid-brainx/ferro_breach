# Ferrobreach and four known tools on code

We ran these on 2 January 2027 to learn what we miss. All projects and images are
public ones, in old versions, so they have many known weaknesses.

## Weak packages: osv-scanner 2.8.1

[osv-scanner](https://github.com/google/osv-scanner) comes from Google and uses the
same OSV list. The table counts packages with at least one known weakness.

| Project file | Ferrobreach | osv-scanner | Both |
| --- | --- | --- | --- |
| npm, `package-lock.json` | 98 | 98 | 98 |
| yarn, `yarn.lock` | 141 | 141 | 141 |
| pnpm, `pnpm-lock.yaml` | 133 | 131 | 131 |
| gem, `Gemfile.lock` | 34 | 35 | 34 |
| Composer, `composer.lock` | 28 | 28 | 28 |
| Python, `poetry.lock` (two projects) | 63 | 63 | 63 |
| Python, `requirements.txt` | 12 | 12 | 12 |
| Go, `go.mod` | 24 | 24 | 24 |
| Rust, `Cargo.lock` | 6 | 6 | 6 |

- **The gem that we miss** comes straight from a Git project. We say "not checked"
  for it, because its version number does not tell which code is inside.
- **The two that only we find** are in the pnpm file. They are marked as tools for
  developers there, and both versions are on the OSV list.
- **Java was not compared.** osv-scanner asks other servers for the packages of
  your packages in `pom.xml`, and our test computer could not reach them. We do
  not do this at all. We say "not checked".

## Container images: osv-scanner

| Image | System | Ferrobreach | osv-scanner | Both |
| --- | --- | --- | --- | --- |
| nginx 1.31.11 | Alpine | 2 | 2 | 2 |
| httpd 2.4 | Alpine | 1 | 1 | 1 |
| redis 8.12.2 | Alpine | 1 | 1 | 1 |
| moto 5.2.7 | Alpine | 4 | 4 | 4 |
| Juice Shop 20.5.0 | Debian 13 | 39 | 40 | 39 |
| ubuntu 24.04 | Ubuntu | 4 | 15 | 4 |
| node 24 slim | Debian 12 | 5 | 24 | 0 |

The difference in the last three rows is mostly system packages **without a
repaired version**. We put them together in one problem for each image, because
nobody can update them today. We also leave out what Debian itself calls
unimportant. In the Node image, only we looked at the packages of npm itself.

**What this comparison found in our tool.** Our first version said that the
Debian image was fine. The list for "Debian 13" still exists, but nobody has
updated it since October 2024. Now we use the list that is alive, refuse every
list that is older than 30 days, and say "not checked" when a list does not know
your version of the system.

## Secrets: gitleaks

[gitleaks](https://github.com/gitleaks/gitleaks) looks for keys in Git history. We
ran both on six public practice projects.

- Every private key and AWS key that gitleaks found, we found too.
- Only we found a database address with a password.
- gitleaks reports more in tests, log files and examples. We take only keys with a
  fixed form there. So we can miss a real password that somebody wrote in a test.
- We do not report login tokens (JWT). gitleaks does. In these projects they were
  all in test files, and most tokens end after some hours.
- gitleaks knows many more kinds of keys than our 23.

**What this comparison found in our tool.** One project has 46,000 old files. We
needed 184 seconds, and now we need 6.

## Settings: hadolint 2.17.0 and zizmor 1.34.0

[hadolint](https://github.com/hadolint/hadolint) reads Dockerfiles, and
[zizmor](https://github.com/zizmorcore/zizmor) reads GitHub workflows.

- **Only we report** that an app runs as root when the Dockerfile names no user, and
  that a build copies the whole folder.
- **hadolint also reports** style and size, such as too many `RUN` lines, and system
  packages without a version. We leave that out, because it is no way in for an
  attacker.
- **zizmor also reports** `github.ref` inside a command, saved login data after a
  checkout, and risks with caches. The first two are real but small, and only people
  who may already push can use the first one. If workflows matter much to you, run
  zizmor too.

## Please read this fairly

osv-scanner and gitleaks are more mature and know more formats. Our advantage is
different: one tool, one list with the most dangerous problem on top, a fix for each
one, and a new check after the repair.
