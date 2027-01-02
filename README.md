# Ferrobreach

Ferrobreach finds weaknesses in web apps and AWS, shows how they join into one
attack, and gives the fix for each one. It is written in Rust and runs on your
own computer. Its first job is to help keep its owner's own app and cloud safe.

**Status: App M4.** It looks at your site from outside, and at your code, packages
and Docker images from inside, with 53 checks. It saves the results on your
computer, explains each problem with an exact fix, and checks again after you
repaired it. A GitHub Action stops pull requests that bring a new problem. It
does not log in or attack yet.
We first finish the tool for web applications (App M1 to App M10),
then add AWS (AWS M1 to AWS M6), and build an optional web dashboard last.

![The results page in the browser](docs/images/m3-report.png)

## Try it

You need [Rust](https://rustup.rs). The right version installs itself.

```sh
cargo run -- init --lab           # allow only the practice lab on your computer
cargo run -- check my-lab         # may I test this?
cargo run -- check example.com    # refused: it is not in your scope file
docker compose -f lab/compose.yaml up -d --wait    # start the practice lab
cargo run -- scan my-lab          # look for weaknesses
cargo run -- scan weak-code       # look for weaknesses in code
cargo run -- report --open        # see them in your browser
cargo run -- view                 # or in a screen in the terminal
cargo run -- fix FB-001           # how to repair one
cargo run -- verify FB-001        # is it really repaired?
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
| Read everything in one PDF, with pictures | [Guide for applications](docs/guides/applications.pdf) |
| Use the tool | [Usage guide](docs/USAGE-GUIDE.md) |
| Know how one feature works | [Feature pages](docs/features/) |
| See how it was built, step by step | [Build journal](docs/BUILD-JOURNAL.md) |
| Understand the code | Lessons: [App M1](docs/learn/m1.md), [App M2](docs/learn/m2.md), [App M3](docs/learn/m3.md), [App M4](docs/learn/m4.md) |
| Stop unsafe pull requests | [Pull request gate](docs/features/pull-request-gate.md) |
| Compare it with other tools | [ZAP](docs/compare/zap-m2.md), [osv-scanner, gitleaks and others](docs/compare/code-m4.md) |
| Know what comes next | [Plan](docs/PLAN.md) |
| Know how the tool itself could be attacked | [Threat model](docs/THREAT-MODEL.md) |
| Practise safely | [Practice lab](lab/README.md) |

## Work on the code

`./scripts/check.sh` runs every check that must pass before a commit.
