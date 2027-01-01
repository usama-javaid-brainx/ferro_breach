# Ferrobreach

Ferrobreach finds weaknesses in web apps and AWS, shows how they join into one
attack, and gives the fix for each one. It is written in Rust and runs on your
own computer. Its first job is to help keep its owner's own app and cloud safe.

**Status: base code.** The project builds and its checks run. There are no scans
yet. The first milestone, App M1, comes as a pull request from branch `m1`.

## Try it

You need [Rust](https://rustup.rs). The right version installs itself.

```sh
cargo run -- --help
```

## What is here

| Folder or file | What it is |
| --- | --- |
| `crates/core` | The part that decides. It never touches the network |
| `crates/app` | The `ferrobreach` command that you type |
| `scripts/check.sh` | Every check that must pass before a commit |
| `.github/workflows` | Runs the same checks on every pull request |
| [docs/PLAN.md](docs/PLAN.md) | All milestones |
| [docs/BUILD-JOURNAL.md](docs/BUILD-JOURNAL.md) | How it was built, step by step |
| [docs/PROTECT-NOW.md](docs/PROTECT-NOW.md) | Protect your app and cloud today |
