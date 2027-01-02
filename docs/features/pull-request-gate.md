# Pull request gate

**What it does.** It stops a pull request that brings a new security problem. Old
problems do not stop anyone, so you can start today.

**Everyday example.** The guard at the door of a shop. He does not clean up the
shop, but nobody brings a new danger in.

**How it works inside.** `scripts/gate.sh` makes two clean copies of your code:
before the change and after it. It scans both and compares. The gate closes when:

- a problem is new and at least as bad as you chose, or
- something could not be checked that was checked before, or
- the tool itself had trouble, for example with a download.

A key that one commit adds and the next one deletes is stopped too, because the
history keeps it. The public log shows only what is new, never your old problems.

**How to use it.** Put this in `.github/workflows/security.yml`:

```yaml
name: Security
on: pull_request
permissions:
  contents: read
jobs:
  gate:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
          fetch-depth: 0
      - uses: usama-javaid-brainx/ferro_breach@COMMIT
        with:
          fail-on: high
```

In the place of `COMMIT`, write the full number of a commit that you trust. Then
open the settings of your repository on GitHub and add a rule for `main` that
requires the check `gate`. Without this rule, GitHub shows a red cross but still
lets people merge.

On your own computer, before you push:

```sh
scripts/gate.sh target/release/ferrobreach . main HEAD high
```

**What it can't do.** Somebody who may change the workflow file can switch the gate
off in the same pull request. So let a second person approve changes in `.github`.
An update from one weak version of a package to another weak version counts as new.
The gate does not look at Docker images. The first run takes some minutes,
because the tool is built each time.
