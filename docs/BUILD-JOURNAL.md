# Build journal

Every step of building Ferrobreach, in order and in plain English. Steps 2 to 4
are on branch `m1` until its pull request is merged.

## Step 1. The plan (31 December 2026)

**What we wanted.** One tool that finds weaknesses in web apps and AWS, and
also gives the fixes.

**What we did.** We studied Prowler, the best-known open source tool in this
field. We listed 40 features and divided them into 12 milestones.

**Why this way.** Prowler has far more checks than one person can write. So we
chose what it does less: testing the app from outside, joining web and AWS
problems, and fixes with an undo.

**What went wrong.** We first wanted to beat Prowler everywhere. That is not
realistic, and the plan says so.

**Try it yourself.** Read [PLAN.md](PLAN.md).

## Step 2. The safety gate (31 December 2026, branch `m1`)

**What we wanted.** The tool must refuse everything without permission, before
it can scan anything.

**What we did.**

1. Made two parts: `crates/core` decides, and `crates/app` is the command you
   type.
2. Wrote the scope gate, which reads `scope.toml` and hands out tickets.
3. Added the three test levels, with `look` as the default.
4. Added the speed limit, secret hiding and the activity log.
5. Added the commands `init`, `check` and `log`.

**Why this way.** We could check permission at the start of the program with
one `if`. But someone can forget an `if` later. A ticket can't be forgotten,
because the code does not compile without it.

We chose TOML for the permission file because it allows comments. JSON does
not.

**What went wrong.**

- A normal limit of five a second lets five requests leave together, and more
  soon after. That can be almost ten in one second. We now give one turn every
  200 milliseconds.
- The first log printed line breaks from a target name. A tricky name could
  have added a false line. All control characters are now removed.

- We first used `chrono` for dates. `cargo audit` then warned that nobody
  maintains it any more (RUSTSEC-2026-0543). A security tool should not start
  on a library that gets no repairs, so we changed to `jiff`.

**Try it yourself.** `cargo run -- init --lab`, then
`cargo run -- check example.com`.

## Step 3. The practice lab (31 December 2026, branch `m1`)

**What we wanted.** Something weak that we are allowed to attack.

**What we did.** Made a small weak site and a repaired copy, and added an open
Redis, a pretend AWS account and OWASP Juice Shop.

**Why this way.** The repaired copy shows false alarms. A scanner that
complains about it is wrong.

**What went wrong.** The usual ports 3000, 5000 and 6379 are often taken on a
developer's Mac, so we moved them.

**Try it yourself.** See [the lab page](../lab/README.md).

## Step 4. A new plan for the dashboard (1 January 2027, branch `m1`)

**What we wanted.** A terminal tool that people install, and a website that
shows their findings. But nobody should be forced to send their weaknesses to
us.

**What we did.** We changed only the plan and the milestone numbers. No new
part is built yet.

1. Results stay on the user's computer. The tool works without an account.
2. A user with a paid account can add `--push-to-cloud` and an API key to send
   the findings to the website.
3. The website will use React, with an API in Rust and a PostgreSQL database.
4. The old M6 became two milestones, one for the API and push and one for the
   website. M14 puts everything online.
5. Free users can also see their findings as a visual screen inside the
   terminal, with `ferrobreach view`. The first version comes in M3, and attack
   paths join in M5.
6. The results must be easy to understand without a security background. So M3
   also makes one HTML page that opens in the browser, works offline and starts
   with the worst problem and what to fix first.

**Why this way.** The API in Rust can share code with the terminal tool. Nest
would need the same rules written twice. We chose PostgreSQL and not MongoDB
because users, scans and findings are closely linked, and because it can help
to keep one customer's data away from another.

**What went wrong.** The first plan had a dashboard only on your own computer,
made without React. That did not fit the product we want.

**Try it yourself.** Read [PLAN.md](PLAN.md).

## Step 5. A security review of the plan (1 January 2027, branch `m1`)

**What we wanted.** The real goal became clear: the owner's own app and cloud
must be safe. So we tested the whole plan against that goal.

**What we did.**

1. Wrote [PROTECT-NOW.md](PROTECT-NOW.md), with steps that work today using
   other tools. Attackers don't wait until our tool is ready.
2. Moved code checks to M6 and alerts to M7. Moved the API to M10, the website
   to M11 and guided AWS changes to M12.
3. Planned the first look at the real website after M2 and the first read-only
   scan of the real AWS account after M4. Each one needs a yes first.
4. Added six features, such as "what was not checked" and proof of ownership.
5. Wrote down what a scanner can't protect against.
6. Added the working rules of a senior security engineer to `CLAUDE.md`.

**Why this way.** In Verizon's 2026 report, 31% of breaches began with
attackers using a software weakness. Finding old packages and leaked keys
therefore helps more than a dashboard does.

**What went wrong.** The old plan was built to compare well with Prowler and to
look good in a portfolio. It would have scanned the real AWS account only in
M9, and nobody had asked what protects it until then.

**Try it yourself.** Start with step 1 in [PROTECT-NOW.md](PROTECT-NOW.md).

## Step 6. Two parts, one after the other (1 January 2027, branch `m1`)

**What we wanted.** Build the whole terminal tool first and test it well. Build
the web dashboard after that, as its own piece of work.

**What we did.** We divided the milestones into two lists:

1. Part 1, the terminal tool: M1 to M11. The last one tests everything and
   releases version 1.0.
2. Part 2, the web dashboard: Web M1 to Web M6. Its branches are called
   `web-m1`, `web-m2` and so on.

The command `--push-to-cloud` moved to Web M2, because it can't be tested before
the API exists. Guided AWS changes are now Terminal M10. Older steps in this
journal still use the old numbers.

**Why this way.** One finished thing is safer than two half-finished things. The
terminal tool also protects the owner's own systems without the website.

**What went wrong.** Two lists that both start at M1 are easy to mix up. So "M4"
alone always means the terminal tool, and we write "Web M4" in full.

**Try it yourself.** Read both lists at the top of [PLAN.md](PLAN.md).

## Step 7. Applications first, then AWS (1 January 2027, branch `m1`)

**What we wanted.** Finish the tool for web applications completely before we
start with AWS. Also, be clear about which kinds of apps it can check.

**What we did.**

1. Divided the terminal tool into two sections: App M1 to App M10, and then
   AWS M1 to AWS M6. The website stays last.
2. Added framework checks for React, Next.js, Express, Rails, Laravel and Django
   (App M5). The package check also covers gems and Composer.
3. Solved the React problem. A React page is empty until a browser runs it, so
   the page finder uses a real browser, an OpenAPI file or a recording (App M6).
4. Divided the attack paths. Paths inside the app come in App M8, and paths from
   the app into the cloud come in AWS M2.
5. Added a monthly list to [PROTECT-NOW.md](PROTECT-NOW.md), because our own AWS
   checks now come later.

**Why this way.** One finished part is more useful than two half parts.

**What went wrong.** The old plan would have read only the HTML of a page. It
would have seen almost nothing in a React app and could have said "no problems".

**Try it yourself.** Read "How the application tool works" in
[PLAN.md](PLAN.md).

## Step 8. Compared with Prowler's terminal tool (1 January 2027, branch `m1`)

**What we wanted.** Check that our terminal tool has everything that Prowler's
terminal tool has, and more.

**What we did.**

1. Read the options and guides of Prowler's terminal tool, one by one.
2. Found gaps and added ten features (59 to 68): choose checks, container
   images, your own checks, GitHub settings, a repair report, compare two scans,
   your own settings, several AWS accounts, secrets in AWS settings, and signs
   of an attack.
3. Added a table to [PLAN.md](PLAN.md) that says for each Prowler feature if we
   are better, the same or smaller.

**Why this way.** Prowler is strong at cloud settings. We win by protecting the
web application and showing how a hole in it leads into AWS.

**What went wrong.** The plan was not complete. It had no way to run only some
checks, which is a basic feature. We also can't match Prowler's 662 AWS checks
or its many clouds, so the plan says that openly.

**Try it yourself.** Read "Ferrobreach against Prowler" in [PLAN.md](PLAN.md).

## Step 9. The base code (1 January 2027, branch `main`)

**What we wanted.** A clean start on `main`, so that each milestone can come as
its own pull request.

**What we did.**

1. Moved the project into its own folder, `ferro_breach`, with its own Git
   repository.
2. Put only the base code on `main`: two empty parts that build, the rules for
   the code, the plan, and the script that runs all checks.
3. Added a GitHub Action that runs the same checks on every pull request. It can
   read the code and nothing else.
4. Kept the safety gate, the lab and the lesson on `m1`.

**Why this way.** A pull request shows only what is new. If everything was on
`main` already, there would be nothing to review.

**What went wrong.** Nothing yet.

**Try it yourself.** `cargo run -- --help`, then `./scripts/check.sh`.

## Step 10. App M1 is finished (1 January 2027, branch `m1`)

**What we wanted.** Complete the last three functions, and look at the whole
milestone again as an attacker would.

**What we did.**

1. Wrote the three functions that were left as exercises: the last day of a
   permission, one way to write a host, and secret names. They now live in
   `scope.rs` and `secret.rs`, next to the code that uses them.
2. Turned on the ten tests that waited for them, and added new ones.
3. Explained each function in [the App M1 lesson](learn/m1.md).
4. Put the code on a public GitHub repository, and added three PDF guides to the
   plan, one for each part.

**Why this way.** The owner asked Claude to write all the code from now on. The
lesson explains it, so nothing is a black box.

**What went wrong.** The review found two leaks, and both are repaired:

- If you typed `check https://me:password@site`, the password was shown and
  saved in the activity log.
- If the log folder already existed and was open to other users, they could read
  the log file. Now the file itself is private too.

**Try it yourself.** `cargo run -- init --lab`, then
`cargo run -- check my-lab`.

## Step 11. App M2, the first scan (2 January 2027, branch `m2`)

**What we wanted.** Look at a website from outside, like a careful visitor, and
say what is weak. Find everything we planted in the lab, and stay quiet about
the repaired copy.

**What we did.**

1. Built one door to the network. It asks for the ticket, keeps the speed, and
   writes the log before each request.
2. Wrote 27 checks in seven groups: ports, HTTPS, headers, cookies, files,
   JavaScript and DNS. Each one has a reason and a short fix.
3. Added `ferrobreach checks` and `ferrobreach scan`, with ways to choose.
4. Added the line `ports` to the scope file, so that a scan of the lab does not
   touch other programs on your computer.
5. Planted more mistakes in the lab, and added a site with weak HTTPS.
6. Compared the result with ZAP. See [the table](compare/zap-m2.md).

**Why this way.** A scanner that cries wolf is soon ignored. So the repaired
site answers "200 OK" to every address, like many React apps do, and the tests
fail if the tool reports even one problem there.

**What went wrong.**

- A firewall that refuses every visit first looked like a site without
  problems. Now it is "not checked".
- The old lab permission covered every port of your computer, also programs that
  have nothing to do with the lab. New files list only the lab ports.

**What is still weak.** The tool does not log in, so it can't see what is behind
the login. It reads headers only on the home page. Results are not saved yet.
Nobody has used it on a real website yet.

**Try it yourself.** Start the lab, then `cargo run -- scan my-lab`. Read the
[App M2 lesson](learn/m2.md).

## Step 12. App M3, fixes and results (2 January 2027, branch `m3`), version 0.1

**What we wanted.** Someone without a security background opens the page, sees
the worst problem, and knows how to fix it. And after the fix, the tool proves it.

**What we did.**

1. Saved the results in one private file. Each problem keeps its number.
2. Wrote a full fix card for all 27 checks, for the technologies people use.
3. Added `fix`, `verify`, `view`, `report` and `delete`.
4. Made the results page for the browser, and CSV, JSON and SARIF files. The
   SARIF file passes the official schema.
5. Made the repair report, and the first PDF guide.

**Why this way.** The terminal and the page use the same data, the same words and
the same colours. People can use the one they like.

**What went wrong.**

- The first idea for "fixed" was: the problem is not in the new scan. That is
  wrong when the page is down, or when no link leads there any more. Now the tool
  always visits the same place again.
- Our three cookie cards for Nginx worked alone, but not together. The test
  found it.
- The first list showed the same problem in two different places of the list.

**What is still weak.** Nobody outside the project has read the page yet, so "easy
to understand" is our opinion. The fixes for Rails, Laravel, Django, Express and
Next.js come from the official guides and were not run in a real app. The tool
still does not log in. One small library, `basic-toml`, is no longer maintained. It
comes with askama, our page maker, and works only while the tool is being built.
It never sees a scanned site. We look at it again in App M4.

**Try it yourself.** Usage guide, steps 12 to 15.

## Step 13. App M4, code and packages (2 January 2027, branch `m4`)

**What we wanted.** Look at the app from inside: keys, packages, settings files and
Docker images. And stop a new mistake before it reaches the live app.

**What we did.**

1. The scope file now also allows code folders and Docker images.
2. Wrote 26 checks with a full fix card each. Together with the website checks we have
   53.
3. Made a small practice project with planted mistakes, and a repaired copy.
4. Made the gate for pull requests, and a GitHub Action. Our own pull requests go
   through it from now on.
5. Compared the results with osv-scanner, gitleaks, hadolint and zizmor. See
   [the tables](compare/code-m4.md).

**Why this way.** The public service OSV can answer questions about single packages.
We download the whole list instead. It is slower once a day, but nobody learns which
weak packages you use.

**What went wrong.**

- The tool said that a Debian image was fine, and it was not. The list for that
  version of Debian still exists but was last updated in October 2024. Now old lists
  are refused. This was our most dangerous mistake so far.
- A project without any file left was treated as "not in Git". So a deleted key in its
  history was called repaired. A test found it.
- A long history took 184 seconds. Now it takes 6.
- The invented key in our own test was a false alarm. Addresses that are made for
  examples, such as `db.example`, no longer count.

**What is still weak.** The tool does not know if your app really uses the weak part of a
package. It knows 23 kinds of keys, and gitleaks knows many more. It does not read
Kubernetes or Terraform. The gate builds the tool each time, which takes some minutes
until App M10 brings ready programs. We ran the fix cards for Nginx, Apache and Docker,
but not the ones for Rails, Laravel and Django. Nobody has used it on a real project
of the owner yet.

**One less worry.** In App M3 we wrote that `basic-toml` is no longer maintained. It
belonged to an option of askama that we do not use. The option is off now, and the
library is gone.

**Try it yourself.** Usage guide, steps 17 and 18. Then the
[App M4 lesson](learn/m4.md).
