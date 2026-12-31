# Ferrobreach build plan

31 December 2026

Ferrobreach will find weaknesses in web apps and AWS, show how they join into one attack, and give the exact fix for each one. It is written in Rust, runs on your own computer as one program, and is built in 12 milestones. Each milestone starts only after a go-ahead.

**All 12 milestones**

- **M1, Foundation:** the project setup, the safety gate that allows only permitted targets, and the practice lab.
- **M2, Web app from outside:** checks for open ports, HTTPS, security headers, cookies, exposed files and DNS.
- **M3, Fixes and reports (version 0.1):** a fix for every M2 problem, a new check after you fix it, and reports.
- **M4, Inside AWS:** 12 core AWS checks, each with its fix, using read-only access.
- **M5, Attack paths:** joins web and AWS problems into one path and shows what to fix first.
- **M6, Dashboard (version 0.5):** findings, attack path pictures, fixes and scan history. This is the first version for your portfolio.
- **M7, Active app tests:** tests for login, access control, injection and server-side request forgery (SSRF). Off until you allow it.
- **M8, AWS in depth:** about 45 more checks, all regions, and how an attacker gains more permissions.
- **M9, Code checks:** finds secrets, weak packages, and Terraform and Docker problems, and can stop an unsafe pull request.
- **M10, Guided fixes:** makes safe AWS changes one at a time, only after your yes, with undo.
- **M11, Watch and alert:** scheduled scans, alerts for new problems, and OWASP and CIS views.
- **M12, Release (version 1.0):** Prowler import, a public comparison, Mac and Linux downloads, and the finished usage guide.

The "Milestones" section further down has the details: what gets built, what you learn, and when each one is done.

**How I read your message**

- “I dont want to make the application together” means you don’t want everything built at once. We finish one milestone, you check it, then we start the next.
- `Main -> m1 -> m2` means stacked branches: `m1` starts from `main`, `m2` starts from `m1`, and so on.

Tell me if either is wrong.

**Decision, 31 December 2026:** start M1, and learn as we build. Each milestone leaves small pieces for the owner to write.

## Breacher and protector

Every weakness goes through the same four steps. The first two are the breacher, the last two are the protector.

| Step | Side | What happens | Example |
| --- | --- | --- | --- |
| 1. Find | Breacher | Look at the app from outside and at AWS from inside | A web port is open, and the server allows the old metadata service (IMDSv1) |
| 2. Join | Breacher | Connect small problems into one attack path, marked **proven** or **possible** | A bug in the app could give away the server’s AWS keys |
| 3. Fix | Protector | Show the exact fix, what it may break and how to undo it | Require IMDSv2: one AWS command and the Terraform line |
| 4. Check again | Protector | Run the same check again and record before and after | The path is broken |

**One rule holds this together: no check is finished until its fix is written and tested.** The automatic tests will fail if a check has no fix.

## Ferrobreach against Prowler

Ferrobreach can be better at joining web and cloud evidence, explaining, safe fixing and simple setup. It can’t beat Prowler in every aspect. Prowler has [662 AWS checks and more than 20 providers](https://github.com/prowler-cloud/prowler), built by a company and a large community. My answer to that gap is M12: Ferrobreach imports Prowler’s results, so you get its wide coverage plus our joining and fixes.

Prowler comes in two forms: a free open source version, and Prowler Cloud at [$99 per cloud account per month](https://prowler.com/pricing). Several of its best features are only in the paid one.

### Where we aim to be better

| Area | Prowler today | Ferrobreach plan | Milestone |
| --- | --- | --- | --- |
| Web app testing | Checks cloud settings. I found no web app scanner in its documentation | Tests the running app: TLS, headers, cookies, exposed files, then login, access control and injection | M2, M7 |
| Proof from outside | Free: looks up your addresses in [Shodan](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/cli/tutorials/pentesting.mdx). Paid: Censys validation | Connects to your own server itself and records what answered. Free | M2, M5 |
| Attack paths | Free: [AWS graph](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/tutorials/prowler-app-attack-paths.mdx) where you choose a query. Paid: [ready-made issues with a verdict](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/tutorials/prowler-app-issues.mdx) | Paths appear without writing a query and start in the web app. Each one names the single fix that breaks most paths | M5 |
| Fixes | Free: advice, plus [fixers for some checks](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/cli/tutorials/fixer.mdx) that change the account. Paid: guided and automatic fixes, with undo for some | Every check has a fix, a warning about what may break, an undo step and a new check. For cloud and app code. Free | M3, M10 |
| Permission to test | Scans whatever account its credentials can open | Refuses any target that is not in your scope file, enforced by the Rust compiler | M1 |
| Setup | The command line tool is one Python package. The [self-hosted dashboard](https://github.com/prowler-cloud/prowler/blob/master/docs/getting-started/products/prowler-app.mdx) needs PostgreSQL, Valkey, Neo4j and four components | One file to download, dashboard included. No separate database | M6, M12 |
| Plain language | Written for security teams | Written for a developer with no security background | All |

### Where we match the basics

Reports in HTML, JSON and SARIF, mute lists, scan history, code and Terraform scanning, scheduled scans, Slack alerts and compliance mapping. Ours will be smaller, but good enough for one developer or a small team.

### Where Prowler stays ahead

| Area | Prowler | Our honest position |
| --- | --- | --- |
| Number of checks | 662 for AWS | About 60 for AWS at v1.0, chosen because they appear in real attack paths |
| Other clouds | Azure, Google Cloud, Kubernetes, Microsoft 365 and more | AWS only. Others after v1.0 |
| Compliance | 50 AWS frameworks | OWASP Top 10 and CIS AWS only |
| Permission attack research | Dozens of ready AWS privilege escalation queries | About 10 of the best known techniques |
| Watching changes live | [Paid feature](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/tutorials/prowler-cloud-realtime.mdx) that reacts within minutes | Scheduled scans only |
| Teams | Users, roles and single sign-on | One user on one computer |
| Trust | Years of real use | New. Our public test results have to earn it |

In M12 we run both tools on the same weak test account and publish the result, including where Prowler wins. That honesty will help you in an interview more than a claim to beat it everywhere.

## All features

There are 40 features, listed with the milestone that builds them. Each one gets its own small page in `docs/features/`.

### Safety and base

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 1 | Scope gate | Refuses any website or AWS account that is not in `scope.toml`, or whose permission date has passed | M1 |
| 2 | Test levels | Three levels per target: look only, active tests, apply fixes. The default is look only | M1 |
| 3 | Speed limit | At most five web requests a second to one host | M1 |
| 4 | Secret hiding | Never saves or prints a password or key it finds, only where it was | M1 |
| 5 | Activity log | Records every request and AWS call the tool made, so you can show what you did | M1 |
| 6 | Practice lab | Starts weak apps and a pretend AWS account on your computer with one command | M1 |

### Breacher: web apps

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 7 | Open ports | Finds databases, SSH and admin ports that answer | M2 |
| 8 | HTTPS and certificates | Finds missing redirects, old TLS versions and certificates that are wrong or near expiry | M2 |
| 9 | Security headers and CORS | Finds missing protections and rules that let any website read your data | M2 |
| 10 | Cookies | Finds login cookies without Secure, HttpOnly or SameSite | M2 |
| 11 | Exposed files | Finds public `.env`, `.git`, backups and debug pages, without false alarms from custom 404 pages | M2 |
| 12 | DNS | Finds forgotten subdomains and missing email protection (SPF, DMARC) | M2 |
| 13 | Page finder | Visits the app, also while logged in, to list its pages, forms and API addresses | M7 |
| 14 | Access control test | Uses two test users to see if one can read the other’s data | M7 |
| 15 | Injection tests | Safe probes for SQL injection, cross-site scripting and open redirects | M7 |
| 16 | SSRF test | Checks if the app can be tricked into opening an address we control | M7 |
| 17 | Login protection | Checks lockout, session change after login and weak tokens, with a few requests, never password guessing | M7 |

### Breacher: AWS

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 18 | Core checks | 12 checks on firewalls, IMDSv1, server roles, public storage, old keys, root account and CloudTrail | M4 |
| 19 | Wide checks | About 45 more on RDS, Lambda, load balancers, CloudFront, snapshots, KMS, secrets and GuardDuty | M8 |
| 20 | Permission escalation | Finds about 10 well-known ways a small role can become an administrator | M8 |
| 21 | All regions | Checks every enabled region at the same time and says which calls were denied | M8 |

### Breacher: joining

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 22 | Attack paths | Joins web and AWS facts into a path an attacker could follow | M5 |
| 23 | Proven or possible | Says which steps the tool saw itself and which are assumed | M5 |
| 24 | Fix this first | Finds the one fix that breaks the most paths | M5 |
| 25 | What if | Shows which paths disappear before you change anything | M5 |

### Breacher: code

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 26 | Secrets in code | Finds keys and passwords in files and in Git history | M9 |
| 27 | Weak packages | Compares your lock files with the public OSV vulnerability list | M9 |
| 28 | Terraform and Docker | Finds the same AWS mistakes before they are deployed | M9 |
| 29 | Pull request gate | A GitHub Action that stops a merge when a serious problem is new | M9 |

### Protector

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 30 | Fix cards | Why it matters, exact fix, what may break, how to undo, how to check | M3 |
| 31 | Fixes for your technology | Versions for Nginx, Apache, Node, Django, Rails, Laravel, AWS commands and Terraform | M3, M4 |
| 32 | Verify | Runs one check again and records before and after | M3 |
| 33 | Fix as code | Writes a Terraform or config change as a patch for you to review | M10 |
| 34 | Guided apply | Makes one AWS change after you type yes, saves the old value and can undo it | M10 |

### Seeing and sharing results

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 35 | Reports | HTML that prints to PDF, plus JSON and SARIF | M3 |
| 36 | Dashboard | Overview, findings, path picture, fix cards, history and comparison between two scans | M6 |
| 37 | Accept a risk | Hides a finding with a reason and an end date | M6 |
| 38 | Schedule and alerts | Repeats scans and sends only new problems to Slack or email | M11 |
| 39 | Compliance view | Links findings to OWASP Top 10:2025 and CIS AWS | M11 |
| 40 | Prowler import | Reads a Prowler result file and joins it with our web evidence | M12 |

Left for after v1.0: other clouds, several users, live monitoring, an AI assistant and a plugin system for other people’s checks.

## Technology

Everything is Rust, including the backend and the pages of the dashboard. That gives one language to learn and one file to install.

*Diagram: Every test passes the scope gate first (How the parts of Ferrobreach fit together)*

Command line · You type: ferrobreach scan my-lab\
Dashboard · In your browser, only on your computer\
Scope gate · Reads scope.toml and hands out a ticket. No ticket, no test\
Web checks · Your app, from outside\
AWS checks · Your account, read only\
Code checks · Your repository and Terraform\
Core: findings, attack paths and fixes · Joins plain facts. It never touches the network, so it is easy to test\
Storage · One SQLite file\
Reports · HTML, JSON and SARIF\
Fix output · Patches and guided changes\
Checks collect facts. Only guided changes (M10) can write to AWS, with a separate role and your yes.

### What we use and why

| Part | Choice | Why |
| --- | --- | --- |
| Language | Rust 1.101, edition 2024 | The [current stable version](https://static.rust-lang.org/dist/channel-rust-stable.toml). The compiler itself blocks a scan without permission |
| Command line | `clap` | The usual choice for Rust commands |
| Doing many things at once | `tokio` | The AWS library needs it, and scans become fast |
| Web checks | `reqwest`, `rustls`, `x509-parser`, `hickory-resolver` | Web requests, HTTPS, certificates and DNS |
| Reading web pages | `scraper` | Finds links and forms |
| Speed limit | `governor` | Keeps us at five requests a second |
| AWS | The official AWS SDK for Rust | Read-only calls, using your normal AWS login |
| Attack paths | `petgraph` | A small graph library in memory, instead of a graph database |
| Storage | SQLite through `rusqlite` | One file on your computer, no server |
| Dashboard backend | `axum` | A small web server inside the same program |
| Dashboard pages | `askama` templates, `htmx` and our own CSS | Pages are made in Rust. No React and no Node build, so there are fewer packages that could be attacked |
| Path picture | SVG drawn by our Rust code | Works in the dashboard and in the report |
| Terraform reading | `hcl-rs` | Reads and changes Terraform files |
| Tests | `cargo test`, `wiremock`, `insta` and moto | moto is a pretend AWS account |
| Screenshots | Playwright and VHS | Take the guide’s pictures automatically. Only used for the docs, never shipped |

I compiled the main Rust libraries together in an empty test project on 31 December 2026, and they work with each other. That test ran on Linux with Rust 1.100, not on your Mac.

**Why not React for the dashboard?** It would look the same to a user, but it adds a second language and hundreds of packages. If you want React in your portfolio, tell me before M6.

**Why moto?** LocalStack, the well-known pretend AWS, [now needs an account](https://codenote.net/en/posts/localstack-archived-oss-alternatives-comparison/). moto is free, and the first PathProof code already passed its tests on it.

### Folder layout

```text
cyber_security/
  README.md            what it is, install, first scan
  scope.example.toml   a sample permission file
  crates/
    core/              scope gate, findings, attack paths, fixes, storage
    web/               web checks
    aws/               AWS checks
    code/              code and Terraform checks
    app/               command line, dashboard, reports
  checks/              one text file per check: title, risk, fix, undo
  lab/                 practice apps and the pretend AWS account
  docs/                feature pages, build journal, usage guide
```

The words of each check live in `checks/`, apart from the Rust code. You can improve an explanation or a fix without touching the program.

### Commands

```text
ferrobreach init                    create scope.toml with questions
ferrobreach check my-lab            ask the scope gate, test nothing
ferrobreach log                     show what the tool did
ferrobreach scan my-lab             run all allowed checks
ferrobreach paths                   show the attack paths
ferrobreach fix FB-012              show the fix for one finding
ferrobreach verify FB-012           check again after the fix
ferrobreach report --format html    write a report
ferrobreach ui                      open the dashboard
```

## Milestones

Each milestone ends with something you can run. I stop after each one, and the next starts only when you say so. I have not put dates here, because the pace depends on your hours and on the way of working you choose.

### M1. Foundation and safety gate (branch `m1`)

- **Build:** the project folders, `ferrobreach init`, the scope gate, test levels, speed limit, secret hiding, activity log, storage and the practice lab.
- **You learn:** structs, private fields, `Result`, and why written permission comes first.
- **Done when:** `my-lab` is allowed, `example.com` is refused, and code that skips the gate does not compile.

### M2. Breacher: the app from outside (branch `m2`)

- **Build:** ports, HTTPS and certificates, security headers and CORS, cookies, exposed files, and DNS.
- **You learn:** async Rust, how HTTPS and cookies work, and how to avoid false alarms.
- **Done when:** it finds every planted weakness in the lab and reports nothing on the repaired copy.

### M3. Protector: fixes and reports (branch `m3`), version 0.1

- **Build:** fix cards for every M2 check, `fix`, `verify`, and reports in HTML, JSON and SARIF.
- **You learn:** traits, templates, and how to explain a risk to someone who is not technical.
- **Done when:** you repair one lab weakness using only the fix card, and `verify` shows before and after.

### M4. Breacher: inside AWS (branch `m4`)

- **Build:** 12 core AWS checks with their fixes as AWS commands and Terraform, plus a ready-made read-only AWS policy.
- **You learn:** IAM, security groups, IMDSv2, and testing against a pretend AWS account.
- **Done when:** every check has one weak test and one safe test, all passing on moto.

### M5. Attack paths (branch `m5`)

- **Build:** the graph that joins web and AWS facts, proven or possible labels, fix this first, and what if. The first three paths are web app to cloud keys, leaked file to account, and open database.
- **You learn:** graphs, threat modelling and how real breaches happen.
- **Done when:** one suggested fix makes a path disappear in the lab, and what if predicted it.

### M6. Dashboard (branch `m6`), version 0.5

- **Build:** overview, findings with filters, the path picture, fix cards, scan history, comparison and accepted risks. It opens only on your computer and is itself protected against web attacks.
- **You learn:** a web backend in Rust, and defending your own web app.
- **Done when:** a friend who is not technical can say what the worst problem is and how to fix it. This is the version to put in your portfolio.

### M7. Breacher: active app tests (branch `m7`)

- **Build:** the page finder with login, access control, injection, SSRF and login protection tests, with fixes in code for common frameworks.
- **You learn:** the most important parts of the OWASP Top 10, by building the test for each.
- **Done when:** it finds planted flaws in the lab, and refuses to run on a target whose scope does not allow active tests.

### M8. AWS in depth (branch `m8`)

- **Build:** about 45 more AWS checks, permission escalation, all regions, and more attack paths that use them.
- **You learn:** how AWS permissions combine and how attackers climb from a small role.
- **Done when:** all tests pass on moto, and a first read-only scan works on your own empty AWS account.

### M9. Code and pull requests (branch `m9`)

- **Build:** secrets in code, weak packages, Terraform and Docker checks, and the GitHub Action.
- **You learn:** supply chain security and stopping problems before release.
- **Done when:** a pull request with a planted key is stopped, and a clean one passes.

### M10. Protector: guided changes (branch `m10`)

- **Build:** fixes written as patches, then guided apply for a short list of safe AWS changes, each with a preview, a saved old value and undo.
- **You learn:** safe automation and least privilege, because writing uses a separate AWS role.
- **Done when:** on your test account, a change is applied, checked and undone, and nothing happens without your yes.

### M11. Watch, alert and compliance (branch `m11`)

- **Build:** scheduled scans, alerts for new problems only, and the OWASP and CIS views.
- **You learn:** monitoring, and how companies use security standards.
- **Done when:** a new weakness sends one alert, and the next scan does not send it again.

### M12. Prowler import and release (branch `m12`), version 1.0

- **Build:** Prowler import, the public comparison, ready-made downloads for Mac and Linux, and the finished usage guide.
- **You learn:** releasing software that strangers can trust.
- **Done when:** someone who has never seen the tool installs it and completes a first scan using only the guide.

## Git and documents

### Branches

```text
main   README, licence, this plan, empty docs
  m1   foundation
    m2   web checks
      m3   fixes and reports
        ...  up to m12
```

1. After your go-ahead I make the Git repository in your folder and put the starting files on `main`.
2. `m1` starts from `main`. When it is done, you run it, ask questions and approve it.
3. I merge `m1` into `main` and tag it, so `main` always holds the last approved version. Then `m2` starts from `m1`.
4. If we find a mistake in an old milestone, we fix it there and merge it forward.

The repository stays only on your Mac until you ask for GitHub. When you do, I suggest a private repository until v0.5, then public for your portfolio.

### Documents in the repository

| File | For whom | What is inside | When it changes |
| --- | --- | --- | --- |
| `README.md` | A visitor | What the tool is, a picture, install, first scan, safety rules | Every milestone |
| `docs/features/*.md` | A curious user | One short page per feature | Together with the feature |
| `docs/BUILD-JOURNAL.md` | Anyone who wants to know how it was built | Every step in order, in plain English | Every working session |
| `docs/USAGE-GUIDE.md` | A user | Tasks with screenshots, from first scan to fixing a path | Every milestone from M1 |
| `docs/PLAN.md` | Us | A copy of this plan, with finished parts ticked | When the plan changes |
| `docs/THREAT-MODEL.md` | A security reader | How someone could attack or misuse Ferrobreach, and how we stop it | M1, M6, M7, M10 |

Each feature page has the same five parts: what it does, an everyday example, how it works inside, how to use it, and what it can’t do.

Each journal entry also has the same parts:

1. What we wanted
2. What we did, step by step
3. Why we chose this way, and what else we considered
4. What went wrong and how we solved it
5. How to try it yourself

### Screenshots

A small script opens the tool on the practice lab and takes every picture again. The guide therefore always matches the current version, and no real address or account appears in it. M1 to M5 show the terminal and the report. Dashboard pictures start in M6.

## Safety, testing and risks

### Two safety rules change from the PathProof plan

PathProof only looked: it never logged in, attacked or changed anything. You now want a real breacher and protector, so two milestones go further, with limits:

- **M7 sends active tests.** They are off by default, need `level = "active"` in the scope file, use only your own test users, and stop at proof. They never delete data, guess passwords or flood a server.
- **M10 can change AWS.** Only one change at a time, only after you type yes, with a separate role and an undo.

The other rules stay:

- The practice lab comes first. Never scan a company or client system without written permission.
- [AWS allows tests](https://aws.amazon.com/security/penetration-testing/) on your own EC2, RDS, Lambda and some other services without asking. It forbids flooding and taking over S3 buckets or subdomains, so we only report those.
- Results stay on your computer. The exceptions are ones you turn on: alerts, and the package check, which sends package names to OSV.

### How we test

- Every check has a weak example it must report and a safe example it must not.
- Every fix is tested: apply it in the lab, check again, and the problem must be gone.
- Formatting, code warnings, all tests and known weak packages are checked on every milestone.
- Ferrobreach scans its own code and dashboard from M9.

### Main risks

| Risk | What we do |
| --- | --- |
| The plan is large for one person | v0.1, v0.5 and v1.0 are each useful alone. You can stop at any of them |
| False alarms make people ignore the tool | Safe examples in every test, and a clear difference between proven and possible |
| The pretend AWS behaves differently from the real one | From M8 we also use an empty AWS account that belongs to you |
| A forgotten test server costs money | The M12 comparison prints a cost estimate first and deletes everything after |
| Prowler adds a feature we planned | We compare again at M6 and M12 and update the table |
| Someone misuses the tool | The scope gate, the activity log and a clear notice in the README |

### Sources

Checked on 31 December 2026: [Prowler README](https://github.com/prowler-cloud/prowler) and its documentation files linked above, [Prowler pricing](https://prowler.com/pricing), [AWS penetration testing policy](https://aws.amazon.com/security/penetration-testing/), [OWASP Top 10:2025](https://top10.owasp.org/2025/0x00_2025-Introduction/) and [crates.io](https://crates.io) for library versions.
