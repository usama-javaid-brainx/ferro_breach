---
title: Ferrobreach for applications
subtitle: Find weaknesses in your web app, repair them, and prove it
date: Version 0.1, 2 January 2027
---

# What this part does

Ferrobreach looks at your website from outside, like a careful visitor. It finds
open doors, explains each one in plain English, shows the exact fix, and checks
again after you repaired it.

It works with every website, whatever it is made with: React, Next.js, Rails,
Laravel, Django or plain HTML. It runs on your own computer. No account is
needed and nothing is sent to us.

**What version 0.1 does not do yet.** It does not log in, so it can't see the
pages behind your login. It does not attack forms, read your code or look at
AWS. These parts come later.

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
4. 27 **checks** look at ports, HTTPS, headers, cookies, files, JavaScript and
   DNS.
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

# Use the results in other programs

```sh
cargo run -- report --format csv      # a spreadsheet
cargo run -- report --format json     # your own programs
cargo run -- report --format sarif    # GitHub and code editors
```

# See what the tool did

![The activity log](../images/m2-log.png)

# What it can't do

- It sees only the outside. A clean result is **not** proof that the site is
  safe.
- It does not log in, so many login cookies are "not checked".
- It tries 33 well-known ports and only common file names and subdomains.
- It reads the headers only on the home page.
- A closed port counts as fixed, also when the server is only switched off.
- We ran the fixes for Nginx, Redis and Apache. The ones for Rails, Laravel,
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
