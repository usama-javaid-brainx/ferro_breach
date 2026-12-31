# Build journal

Every step of building Ferrobreach, in order and in plain English.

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

## Step 4. Your three functions (waiting)

Write them with [the M1 lesson](learn/m1.md). Then fill in this step yourself:
what you did, what went wrong, and what you learned.
