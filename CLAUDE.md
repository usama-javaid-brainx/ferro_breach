# Instructions for Claude

Ferrobreach finds weaknesses in web apps and AWS and gives the fixes.
Read `docs/PLAN.md` first. Build one milestone at a time, and stop after each.

## The owner
Knows basic Rust and is new to cyber security. Use plain English and one
everyday example for each new idea.

## Learn as we build
- Claude builds and explains. In each milestone, leave about three small
  functions for the owner in an `exercises.rs` file, with an ignored test and
  hints in `docs/learn/`. An unfinished exercise must fail safe.
- Do not write an exercise for the owner unless they ask to see the answer.
  Give a hint first.

## Rules for the tool
- Every target passes `scope.rs` first. Every check asks for a ticket.
- No unsafe code. No `unwrap()` or `expect()` outside tests.
- Only look by default. Active tests come in M8, changes in M11.
- Results stay on the user's computer. Sending them online is always a choice
  (`--push-to-cloud`, from M6). The website never gets AWS access and never
  starts a scan.
- Never show or save a secret.
- No check without a tested fix, a weak example and a safe example.
- "Proven" only when the tool saw it. Otherwise "possible".

## Before each commit
Run `./scripts/check.sh`. Update the feature page, `docs/BUILD-JOURNAL.md` and
`docs/USAGE-GUIDE.md` together with the code.

## Branches
`m1` starts from `main`, `m2` from `m1`, and so on. A milestone is merged into
`main` and tagged only after the owner approves it.
