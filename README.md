# Ferrobreach

Ferrobreach finds weaknesses in web apps and AWS, shows how they join into one
attack, and gives the fix for each one. It is written in Rust and runs on your
own computer. Its first job is to help keep its owner's own app and cloud safe.

**Status: App M2.** It looks at your site from outside with 27 checks: open
ports, HTTPS, headers, cookies, private files, public JavaScript and DNS. It does
not log in or attack yet, and results are not saved yet. We first finish the tool for web applications (App M1 to App M10),
then add AWS (AWS M1 to AWS M6), and build an optional web dashboard last.

![A scan of the weak practice site](docs/images/m2-scan.png)

## Try it

You need [Rust](https://rustup.rs). The right version installs itself.

```sh
cargo run -- init --lab           # allow only the practice lab on your computer
cargo run -- check my-lab         # may I test this?
cargo run -- check example.com    # refused: it is not in your scope file
docker compose -f lab/compose.yaml up -d --wait    # start the practice lab
cargo run -- scan my-lab          # look for weaknesses
cargo run -- log                  # what did the tool do?
```

## Safety rules

1. Test only what you own or have written permission to test.
2. Every target must be in `scope.toml`. There is no option to skip this.
3. The tool only looks, unless the scope file allows more.
4. At most five requests a second go to one host.
5. Passwords and keys are never shown or saved.

## Read more

| I want to | Read |
| --- | --- |
| Protect my app and cloud today, before this tool is ready | [Protect now](docs/PROTECT-NOW.md) |
| Use the tool | [Usage guide](docs/USAGE-GUIDE.md) |
| Know how one feature works | [Feature pages](docs/features/) |
| See how it was built, step by step | [Build journal](docs/BUILD-JOURNAL.md) |
| Understand the code | Lessons: [App M1](docs/learn/m1.md), [App M2](docs/learn/m2.md) |
| Compare it with another tool | [Ferrobreach and ZAP on the lab](docs/compare/zap-m2.md) |
| Know what comes next | [Plan](docs/PLAN.md) |
| Know how the tool itself could be attacked | [Threat model](docs/THREAT-MODEL.md) |
| Practise safely | [Practice lab](lab/README.md) |

## Work on the code

`./scripts/check.sh` runs every check that must pass before a commit.
