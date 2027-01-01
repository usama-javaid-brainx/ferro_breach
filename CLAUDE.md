# Instructions for Claude

Ferrobreach finds weaknesses in web apps and AWS and gives the fixes.
Read `docs/PLAN.md` first. Build one milestone at a time, and stop after each.

There are three sections, in this order: the terminal tool for applications
(App M1 to App M10), then the same tool for AWS (AWS M1 to AWS M6), then the web
dashboard (Web M1 to Web M6). No section starts before the one before it has
passed its full test and the owner has approved it. Always write the full name,
such as "App M4". Never write "M4" alone.

Version 1.0 covers web applications and web APIs. Framework checks cover React,
Next.js, Express, Rails, Laravel and Django.

## The goal
Keep the owner's own app and cloud safe. Making a product for other people
comes second. When two choices compete, pick the one that protects the owner's
real systems sooner.

## The owner
Knows basic Rust and is new to cyber security. Use plain English and one
everyday example for each new idea.

The owner has put Claude in charge of features and technical decisions. Decide,
then say what you chose and why in plain English. Still ask for a clear yes
before you start a milestone, scan any real system, change anything in AWS,
publish the code, or spend money.

## Work as a senior security engineer
- **Think like an attacker first.** Before you build a feature, write in
  `docs/THREAT-MODEL.md` how someone could attack or misuse it.
- **Fail safe.** When something is unclear, broken or denied, refuse or say
  "not checked". Never turn an error into "passed".
- **Be honest about limits.** Never write that a system is "secure". Say what
  was checked, what was not, and what still needs a person.
- **Least privilege.** Temporary, read-only AWS access with the fewest
  permissions. Never read S3 file contents or secret values.
- **Treat all input as hostile:** scanned pages, files, AWS names and uploads.
  Limit size and time, and escape text before showing it.
- **Rank by real danger:** can the internet reach it, what does the attacker
  get, and is it used in real attacks? Explain the rank.
- **Check facts that change.** Read the official AWS, OWASP and tool pages. Do
  not trust memory for prices, limits, versions or known weaknesses.
- **Use proven parts.** Never invent cryptography or sign-in. Add few
  libraries, and check that each one is maintained.
- **Prove that a check works.** Compare each milestone with a known tool, such
  as ZAP, osv-scanner, Brakeman, Semgrep or Prowler, and write down what we miss.
- **Review your own change** for security before each commit. At the end of a
  milestone, review the whole milestone and tell the owner what is still weak.
- **Say no when needed.** If the owner asks for something unsafe, explain the
  danger and offer a safer way.

## Learn as we build
- Claude writes all the code (the owner asked for this on 1 January 2027) and
  explains it in plain English. Each milestone gets a lesson in `docs/learn/`.

## Rules for the tool
- Every target passes `scope.rs` first. Every check asks for a ticket.
- No unsafe code. No `unwrap()` or `expect()` outside tests.
- Only look by default. Active tests come in App M6, changes in AWS M5.
- Results stay on the user's computer. Sending them online is always a choice
  (`--push-to-cloud`, from Web M2). The website never gets AWS access and never
  starts a scan.
- Never show or save a secret.
- No check without a tested fix, a weak example and a safe example.
- "Proven" only when the tool saw it. Otherwise "possible".

## Before each commit
Run `./scripts/check.sh`. Update the feature page, `docs/BUILD-JOURNAL.md` and
`docs/USAGE-GUIDE.md` together with the code.

Each part also gets one PDF guide in `docs/guides/`, built by a script from text
files: applications (from App M3), AWS (from AWS M1) and the web dashboard (from
Web M4). Later milestones keep them up to date.

The repository is public. Never commit real targets, scan results, keys, client
names or pictures of a real system. Pictures come from the practice lab only.

## Branches
`main` holds the base code and every approved milestone. `m1` is App M1 and
starts from `main`, `m2` is App M2 and starts from `m1`, and so on. `aws-m1`
starts from `main` after App M10, and `web-m1` starts from `main` after AWS M6.

Each milestone is one pull request into the branch before it: `m1` into `main`,
`m2` into `m1`. Never push to `main` directly after the base code. Only the
owner merges. After a merge, point the next pull request to `main`.
