---
title: Ferrobreach for applications
subtitle: Find weaknesses in your web app, repair them, and prove it
date: App M4, 2 January 2027
---

# What this part does

Ferrobreach looks at your website from outside, like a careful visitor. It finds
open doors, explains each one in plain English, shows the exact fix, and checks
again after you repaired it.

It can also look inside: at your code, the packages you use, your settings files and
your Docker images.

It works with every website, whatever it is made with: React, Next.js, Rails,
Laravel, Django or plain HTML. It runs on your own computer. No account is
needed and nothing is sent to us.

**What it does not do yet.** It does not log in, so it can't see the pages behind
your login. It does not attack forms, and it does not look at AWS. These parts
come later.

## The three rules

1. **Permission first.** The tool tests only what you wrote in the file
   `scope.toml`. Test only what you own, or what you may test in writing.
2. **Only look.** It sends normal requests, at most five a second. It changes
   nothing.
3. **Be honest.** Every result says if it is proven, and every scan says what it
   did not check.

# How it works inside

![](diagram)

1. You type a command.
2. The **scope gate** reads `scope.toml`. Without a ticket from the gate, no
   part of the tool can send anything.
3. Before each request, the tool waits for its turn and writes the **activity
   log**. So you can always show what you did.
4. 27 **checks** look at your website: ports, HTTPS, headers, cookies, files,
   JavaScript and DNS. 26 more look at your code, packages, settings files and
   Docker images.
5. The **results** go into one private file on your computer. Each problem gets
   a number, such as FB-001, and keeps it.
6. The **fix cards**, the **screen** and the **page** all read that file.

# Install it

You need two free programs:

- [Rust](https://rustup.rs), to build the tool.
- [Docker](https://www.docker.com), only for the practice lab.

```sh
git clone https://github.com/usama-javaid-brainx/ferro_breach.git
cd ferro_breach
cargo run -- --help
```

In this guide the pictures say `ferrobreach`. From the project folder, type
`cargo run --` in its place.

# Your first scan

## 1. Start the practice lab

The lab has small apps with planted mistakes. They run only on your computer.

```sh
docker compose -f lab/compose.yaml up -d --wait
```

## 2. Write the permission

```sh
cargo run -- init --lab
```

![The new permission file](../images/m1-init.png)

## 3. Ask the gate

![Your lab is allowed](../images/m1-allowed.png)

Everything else is refused, and there is no option to skip that.

![A stranger and a higher level are refused](../images/m1-refused.png)

## 4. Scan the weak app

```sh
cargo run -- scan my-lab --ports 8081,16379
```

This finds 14 problems. To see only the worst ones, add `--severity high`:

![The worst problems of the weak app](../images/m3-short.png)

# Read the results

## In the browser

```sh
cargo run -- report --open
```

![The results page](../images/m3-report.png)

Read it from top to bottom:

- **The big number** says how many problems are open.
- **Fix this first** is the worst one. If you have only ten minutes, do this.
- **The bars** show how bad the problems are. See the table below.
- **The list** opens when you click. Choose your technology to see its fix.
- **What was not checked** is as important as the rest.

| Word | Meaning | When to repair it |
| --- | --- | --- |
| Critical | An attacker can do great damage now, without any skill | Today |
| High | A real way in, or data that is already public | This week |
| Medium | It makes another attack possible or easier | This month |
| Low | It helps an attacker a little | When you work there anyway |

The page also works on a phone and in dark mode.

![On a phone](../images/m3-report-phone-dark.png){.phone}

## In the terminal

```sh
cargo run -- view
```

![The visual screen](../images/m3-view.png)

Use the arrows to choose, Enter to open the whole fix, `f` for one severity,
`/` to search, `r` for repaired problems and `q` to leave.

![A whole fix card](../images/m3-view-card.png)

# Repair a problem

## 1. Read the fix card

```sh
cargo run -- fix FB-004 --for nginx
```

![The fix card](../images/m3-fix.png)

Always read **what may break** before you change a live site. Try it on a test
copy first if you have one.

## 2. Make the change

In the lab, put the line below `root /site;` in `lab/weak-app/nginx.conf`. Then
restart the app:

```sh
docker compose -f lab/compose.yaml restart weak-app
```

## 3. Prove it

```sh
cargo run -- verify FB-004
```

![Before and after](../images/m3-verify.png)

| Answer | Meaning |
| --- | --- |
| Fixed | The same check looked at the same place and found nothing wrong |
| Still open | The problem is still there |
| Not checked | There was no clear answer. Nothing changes, because silence is no proof |

## 4. Show it

```sh
cargo run -- report --repaired --open
```

![The repair report](../images/m3-repaired.png)

# Everything it checks

![All checks](../images/m2-checks.png)

You can choose by name, group or severity:

```sh
cargo run -- scan my-lab --only cookies,private-file
cargo run -- scan my-lab --skip dns
cargo run -- scan my-lab --severity high
```

Checks that you leave out are shown as "not checked", never as passed.

![A scan of the repaired app stays quiet](../images/m2-safe.png)

# Scan your own website

Do this only for a site that you own, or with written permission.

1. Move your old `scope.toml` away, then run `cargo run -- init`. Give the exact
   names, such as `shop.example` and `www.shop.example`.
2. Is the site at a hosting company, or behind a firewall service? Read their
   rules for security tests first.
3. Run `cargo run -- scan YOUR-TARGET`.
4. Read the page, and begin with "Fix this first".
5. Repair, then `verify`.

The server log of your site shows the visits with the name `Ferrobreach`.

**Keep the results private.** They show an attacker where to begin. The tool
keeps them in the folder `.ferrobreach`, which only your user can open. Never
put this folder in Git.

# Look inside your code

## Try the practice code

```sh
cargo run --release -- scan weak-code --severity critical
```

![The worst problems in the practice code](../images/m4-short.png)

The first scan downloads public lists of weak packages. The comparison happens on
your computer. Your code and the names of your packages never leave it.

## Scan your own code

Write the folder in `scope.toml`, below the name of your target. The image is only for
apps that use Docker.

```toml
code = ["../my-shop"]
images = ["my-shop:latest"]
```

Then run `cargo run --release -- scan YOUR-TARGET --only code`.

| It looks for | In |
| --- | --- |
| Keys and passwords | All files, and every old version in Git |
| Weak and harmful packages | The lock files of npm, yarn, pnpm, bun, Ruby, PHP, Python, Go, Rust, Java and .NET |
| Dangerous settings | Dockerfile, Compose, Nginx, Apache and GitHub workflows |
| Weak system packages and forgotten keys | Docker images with Debian, Ubuntu or Alpine |

## When it finds a key

1. **Replace the key** at the service, such as AWS or Stripe. This is the real repair.
2. Put the new key in the settings of your server, not in the code.
3. Delete the old one from the code.
4. Look in the log of the service: did somebody use the old key?

Git keeps every old version. So after step 3 the tool says that the key is still in
the history. That is right, and it is harmless once the old key opens nothing.

# Stop a mistake before it is live

The gate compares your change with the version before it. It closes only for new
problems, so old ones do not stop your work.

![The gate stops an invented key](../images/m4-gate.png)

On your computer:

```sh
cargo build --release
scripts/gate.sh target/release/ferrobreach ../my-shop main HEAD high
```

On GitHub, it can look at every pull request. Copy the file from
`docs/features/pull-request-gate.md`. Then open the settings of your repository and
add a rule for `main` that requires the check `gate`. Without this rule, people can
still merge.

# Use the results in other programs

```sh
cargo run -- report --format csv      # a spreadsheet
cargo run -- report --format json     # your own programs
cargo run -- report --format sarif    # GitHub and code editors
```

# See what the tool did

![The activity log](../images/m2-log.png)

# What it can't do

- A clean result is **not** proof that the site is
  safe.
- It does not log in, so many login cookies are "not checked".
- It tries 33 well-known ports and only common file names and subdomains.
- It reads the headers only on the home page.
- In the code it looks for known things: 23 kinds of keys, and weaknesses that are on
  a public list. It does not read your own program for mistakes yet.
- It can't say if a found key still works, or if your app really uses the weak part
  of a package.
- A closed port counts as fixed, also when the server is only switched off.
- We ran the fixes for Nginx, Redis, Apache and Docker. The ones for Rails, Laravel,
  Django, Express and Next.js follow the official guides, but were not run in a
  real app yet.

# When something goes wrong

| Message | What to do |
| --- | --- |
| `I can't read scope.toml` | Run `init`, or go to the folder that has the file |
| `permission ended on ...` | Ask the owner again, then change `expires` |
| `is not in your scope file` | Add it only if you have permission |
| `there are no results yet` | Run a scan first, in the same folder |
| `points to the private address` | Right for a test server? Add that address to `hosts` too |
| `the server asked us to slow down` | Wait some minutes, then scan with fewer checks |
| `I don't have the list of known weaknesses` | The download failed. Check your internet or firewall, and scan again |
| `there is no lock file` | Create it, for example with `npm install`, and put it in Git |
| `GATE CLOSED` | The lines below it name each new problem. Repair them first |
| `port is already allocated` | Another program uses a port of the lab. Stop it |

# Small dictionary

| Word | In plain English |
| --- | --- |
| Port | A numbered door of a computer |
| HTTPS, TLS | A closed envelope around everything that travels |
| Certificate | The passport of a website |
| Header | A note from the server to the browser |
| Content-Security-Policy | The list of places from where a page may load scripts |
| Cookie | A small text that the browser sends back with every request |
| Cross-site scripting | An attacker's script runs in your page |
| CORS | The guest list for other websites that want your data |
| DNS | The phone book of the internet |
| SPF, DMARC | Rules that stop false email in your name |
| Package | A ready part that somebody else wrote |
| Lock file | The exact list of every package and version that your app uses |
| CVE | A worldwide number for one known weakness |
| Container image | A packed suitcase with your app and everything that it needs |
| Pull request | A change that waits for a look before it joins the code |
