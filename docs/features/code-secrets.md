# Secrets in code and in Git history

**What it does.** It finds keys and passwords in your files, and in every old
version of them that Git still has.

**Everyday example.** You write your bank code on a paper, then throw the paper
away. Everyone who goes through the bin can still read it. Git is that bin.

**How it works inside.** `crates/code/src/git.rs` reads all versions with the
program `git`, and only with commands that read. `crates/core/src/keys.rs` knows
23 kinds of keys by their form, such as AWS, GitHub, Stripe and private keys.
Those are **proven** to be keys. A random-looking value next to a name such as
`db_password` is only **possible**, so a person must look.

One key is one problem, also when it stands in ten files. Its place is the
commit where it came in. So when you delete the key from the code, the tool says
"now another problem: it is in the history", and not "fixed".

**How to use it.** `ferrobreach scan NAME --only secrets`

**What it can't do.** It does not try the key, so it can't say if it still works.
It can't tell if you already replaced it. Passwords made of normal words are not
found. In tests, examples and documents only keys with a fixed form count.
Installed packages (`node_modules`) and files over 5 MB are not read.
