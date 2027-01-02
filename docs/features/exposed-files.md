# Exposed files

**What it does.** It finds public files such as `.env`, `.git` and backups,
folders that list their files, and debug pages.

**Everyday example.** Leaving the plan of the house and a spare key on the
doorstep.

**How it works inside.** `crates/web/src/files.rs` asks for 16 files, 6 folders
and 6 debug addresses. Many sites answer "200 OK" to everything, so the status
proves nothing. The tool looks at the first 4 KB and knows each file by its
form: a ZIP begins with `PK`, and `.env` has lines like `NAME=value`.

**How to use it.** `ferrobreach scan NAME --only files`

**What it can't do.** It knows only common names. A backup called
`our-data-7.zip` is not found.
