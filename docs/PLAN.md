# Ferrobreach build plan

1 January 2027

Ferrobreach finds weaknesses in web apps and AWS, shows how they join into one attack, and gives the exact fix for each one. Its first job is to help keep your own app and cloud safe.

We build it in two separate parts, one after the other. Each part has its own milestones:

- **Part 1, the terminal tool (11 milestones):** it scans from the user’s own computer, shows the findings in a visual screen inside the terminal and in an HTML page, and keeps the results there. It is free and needs no account.
- **Part 2, the web dashboard (6 milestones):** it is optional. A user with a paid account adds an API key, and the terminal tool then syncs its findings and statistics to a website.

Part 2 starts only when the terminal tool is finished, fully tested and approved by you.

**Part 1: terminal tool milestones**

- **Terminal M1, Foundation:** the project setup, the safety gate that allows only permitted targets, and the practice lab.
- **Terminal M2, Web app from outside:** checks for open ports, HTTPS, security headers, cookies, exposed files and DNS. It ends with a first careful look at your own website.
- **Terminal M3, Fixes and reports (version 0.1):** a fix for every M2 problem, a new check after you fix it, a visual screen in the terminal, and an easy HTML results page for the browser.
- **Terminal M4, Inside AWS:** 15 core AWS checks, each with its fix, and a list of everything you have open to the internet. It ends with a read-only scan of your own AWS account.
- **Terminal M5, Attack paths:** joins web and AWS problems into one path, draws it in the terminal and shows what to fix first.
- **Terminal M6, Code checks:** finds leaked secrets, weak packages, and Terraform and Docker problems, and can stop an unsafe pull request.
- **Terminal M7, Watch and alert:** scheduled scans and alerts for new problems, because a safe system can become unsafe tomorrow.
- **Terminal M8, Active app tests:** tests for login, access control, injection and server-side request forgery (SSRF). Off until you allow it, and run on a copy of your app first.
- **Terminal M9, AWS in depth (version 0.5):** about 45 more checks, all regions, and how an attacker gains more permissions.
- **Terminal M10, Guided fixes:** makes safe AWS changes one at a time, only after your yes, with undo.
- **Terminal M11, Test everything and release (version 1.0):** a full test of the whole tool, Prowler import, a public comparison, signed Mac and Linux downloads, and the finished usage guide.

**Part 2: web dashboard milestones**

- **Web M1, API and database:** the Rust API and the PostgreSQL database, with accounts, API keys and safe storage for findings.
- **Web M2, Sync from the terminal:** `--push-to-cloud` with an API key, and a preview of what will be sent.
- **Web M3, React website and sign-in:** login with GitHub or Google, and a page to create and cancel API keys.
- **Web M4, Dashboard (version 0.5):** statistics, findings, attack path pictures, fixes and scan history. This is the version for your portfolio.
- **Web M5, Test everything:** a full test and a security test of the API, the website and the sync.
- **Web M6, Go online (version 1.0):** hosting, backups, paid plans and payments.

**How to read the names:** “M4” alone always means Terminal M4. A web milestone is always written in full, such as “Web M4”. Further down, each milestone has its details: what gets built, what you learn, and when it is done.

**How I read your message**

- “I dont want to make the application together” means you don’t want everything built at once. We finish one milestone, you check it, then we start the next.
- `Main -> m1 -> m2` means stacked branches: `m1` starts from `main`, `m2` starts from `m1`, and so on.
- “Paid account” means the hosted dashboard is a paid feature. The terminal tool and all its fixes stay free.

**Decided**

- 31 December 2026: start M1, and learn as we build. Each milestone leaves small pieces for you to write.
- 1 January 2027: results stay local by default, and pushing them online is the user’s choice. The dashboard uses React, a Rust API and PostgreSQL.
- 1 January 2027: free users can see their findings visually inside the terminal tool, with `ferrobreach view`. No account or internet is needed. They also get a real HTML page in the browser, which is the easiest one to read. Both must be easy to understand for someone without a security background. They can also run the dashboard themselves with Docker.
- 1 January 2027: the main goal is that your own app and cloud are safe. Claude decides the features and the technology, and works to the standard of a senior security engineer. You still approve every new milestone, every scan of a real system and every change to AWS.
- 1 January 2027: only the hosted dashboard is paid. All checks and fixes stay free.
- 1 January 2027: two separate parts with their own milestones. First the whole terminal tool, built and tested. Then the web dashboard.

**Open question for you**

- [ ] **Which app and cloud do you want to protect first?** I need to know what the app is built with, where it runs, and who owns the AWS account. If it belongs to your company or a client, we need their written permission before any scan. Please don’t send passwords or keys.

## Your goal: a safe app and a safe cloud

No tool can make a system completely safe. Good security has three layers, and you need all of them:

1. **Close the doors:** find known weaknesses and fix them. Ferrobreach does this.
2. **Notice a break-in:** keep logs and get alerts. AWS services do this. Ferrobreach checks that they are on.
3. **Recover:** have backups that really work, and know what to do on a bad day. Ferrobreach can check that backups exist, but only you can test one.

### Protect yourself now, before Ferrobreach is ready

Attackers won’t wait for M4. These steps use tools that already exist, in order of importance. The details and warnings are in `docs/PROTECT-NOW.md`.

| # | What to do | Why |
| --- | --- | --- |
| 1 | Turn on two-step login (MFA) for AWS root, GitHub, email and your domain company. Use a passkey where you can | One stolen password is then not enough |
| 2 | Delete AWS root access keys, and stop using root for daily work | Root can do everything, and nothing can limit it |
| 3 | Replace long-life AWS keys with [temporary access and roles](https://docs.aws.amazon.com/IAM/latest/UserGuide/best-practices.html) | A key that ends by itself is worth less to a thief |
| 4 | Look for secrets in your code and its history. Replace every key you find | Deleting a leaked key from the code does not make it safe |
| 5 | Update packages and servers, and turn on Dependabot in GitHub | [31% of breaches](https://www.verizon.com/about/news/breach-industry-wide-dbir-finds) in Verizon’s 2026 report began with attackers using a software weakness |
| 6 | Close databases, SSH and admin pages to the internet, and block public S3 access | Robots search for these all day |
| 7 | Turn on [GuardDuty](https://aws.amazon.com/guardduty/pricing/), a CloudTrail trail and a billing alarm | You notice a break-in early. GuardDuty is free for 30 days, then it costs money |
| 8 | Make backups an attacker can’t delete, and restore one as a test | This saves you from ransomware and from mistakes |
| 9 | Run Prowler on your AWS account and the ZAP baseline scan on your website | They give you a first list of problems today |

### When Ferrobreach starts to protect your real systems

| After | What it can do for you |
| --- | --- |
| M2 | Look at your real website from outside, without attacking |
| M3 | Explain each problem, give the fix and check it again |
| M4 | Read your real AWS account, without changing anything |
| M5 | Show which problems join into one attack |
| M6 | Check your code, packages and Terraform |
| M7 | Repeat all of this and tell you when something new appears |
| M8 | Test login and access like an attacker, on a copy of your app first |

Each first scan of a real system needs your yes on that day.

### What Ferrobreach can’t protect you from

| Danger | What helps instead |
| --- | --- |
| A stolen password or a false email that tricks someone | Passkeys or MFA, and a password manager |
| A virus on your laptop | System updates, disk encryption and no unknown programs |
| A mistake in your business rules, such as a refund that works twice | A person who reviews the code and tests the app |
| A weakness nobody knows yet | Few open doors, small permissions, logs and backups |
| A flood of traffic that takes the site down | AWS Shield, CloudFront and rate limits |
| A break-in at a company you depend on | Small permissions for each outside service, and a way to replace keys fast |
| An attacker who is already inside | GuardDuty, CloudTrail and a security specialist |

A clean report means “we found none of the problems we know how to look for”. It never means “you are safe”. If your app holds customer data, pay an independent person to test it as well.

### What the security review changed

| Change | Why |
| --- | --- |
| Code checks moved up to M6 | Leaked keys and old packages are common ways in, so they come before a dashboard |
| Watching and alerts moved up to M7 | One scan is a photo. Protection needs to be repeated |
| The API and dashboard moved behind the checks, and are now Part 2 | They help you sell the tool. They do not make your own systems safer |
| Real scans start in M2 and M4 | In the old plan, your own AWS account waited until M9 |
| M4 also checks GuardDuty, backups and public databases | Finding doors is not enough. You must also notice and recover |
| Every report says what was **not** checked | False confidence is one of the biggest dangers of a scanner |
| Attack tests need proof that you own the target | A line in a file can be wrong or false |
| We compare each milestone with a known tool | A new scanner misses things. We want to know what, before you trust it |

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

Ferrobreach can be better at joining web and cloud evidence, explaining, safe fixing and simple setup. It can’t beat Prowler in every aspect. Prowler has [662 AWS checks and more than 20 providers](https://github.com/prowler-cloud/prowler), built by a company and a large community. My answer to that gap is M11: Ferrobreach imports Prowler’s results, so you get its wide coverage plus our joining and fixes.

Prowler comes in two forms: a free open source version, and Prowler Cloud at [$99 per cloud account per month](https://prowler.com/pricing). Several of its best features are only in the paid one. Its terminal tool also works without an account, and pushing results online also needs a paid plan. So that part of our design is equal to Prowler, not better.

### Where we aim to be better

| Area | Prowler today | Ferrobreach plan | Milestone |
| --- | --- | --- | --- |
| Web app testing | Checks cloud settings. I found no web app scanner in its documentation | Tests the running app: TLS, headers, cookies, exposed files, then login, access control and injection | M2, M8 |
| Proof from outside | Free: looks up your addresses in [Shodan](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/cli/tutorials/pentesting.mdx). Paid: Censys validation | Connects to your own server itself and records what answered. Free | M2, M5 |
| Attack paths | Free: [AWS graph](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/tutorials/prowler-app-attack-paths.mdx) where you choose a query. Paid: [ready-made issues with a verdict](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/tutorials/prowler-app-issues.mdx) | Paths appear without writing a query and start in the web app. Each one names the single fix that breaks most paths. Free in the terminal | M5 |
| Fixes | Free: advice, plus [fixers for some checks](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/cli/tutorials/fixer.mdx) that change the account. Paid: guided and automatic fixes, with undo for some | Every check has a fix, a warning about what may break, an undo step and a new check. For cloud and app code. Free | M3, M10 |
| Permission to test | Scans whatever account its credentials can open | Refuses any target that is not in your scope file, enforced by the Rust compiler | M1 |
| AWS access | Its web app connects to your AWS account and scans from Prowler’s servers. Its terminal tool scans locally | The website never gets AWS access. Scans always run on the user’s computer | Web M1 |
| Seeing what is sent | [Pushes the full scan file](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/tutorials/prowler-import-findings.mdx) after a scan | Shows exactly what would be sent, before the first push and whenever you ask | Web M2 |
| Setup | The terminal tool is one Python package. The [self-hosted dashboard](https://github.com/prowler-cloud/prowler/blob/master/docs/getting-started/products/prowler-app.mdx) needs PostgreSQL, Valkey, Neo4j and four components | The terminal tool is one file. The self-hosted dashboard needs only PostgreSQL, the API and the website | M11, Web M4 |
| Plain language | Written for security teams | Written for a developer with no security background | All |

### Where we match the basics

A free way to see findings without an account, reports in HTML, JSON and SARIF, an optional push to an online dashboard, mute lists, scan history, code and Terraform scanning, scheduled scans, Slack alerts and compliance mapping. Ours will be smaller, but good enough for one developer or a small team.

### Where Prowler stays ahead

| Area | Prowler | Our honest position |
| --- | --- | --- |
| Number of checks | 662 for AWS | About 60 for AWS at v1.0, chosen because they appear in real attack paths |
| Other clouds | Azure, Google Cloud, Kubernetes, Microsoft 365 and more | AWS only. Others after v1.0 |
| Compliance | 50 AWS frameworks | OWASP Top 10 and CIS AWS only |
| Permission attack research | Dozens of ready AWS privilege escalation queries | About 10 of the best known techniques |
| Watching changes live | [Paid feature](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/tutorials/prowler-cloud-realtime.mdx) that reacts within minutes | Scheduled scans only |
| Teams | Users, roles and single sign-on | One person per account. Teams after v1.0 |
| Trust | Years of real use | New. Our public test results have to earn it |
| Free local dashboard | [One command](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/cli/tutorials/dashboard.mdx) opens a local website with charts and many filters | A terminal screen and an HTML report. Simpler, but no local website is left running |

In M11 we run both tools on the same weak test account and publish the result, including where Prowler wins. That honesty will help you in an interview more than a claim to beat it everywhere.

## All features

There are 53 features, listed with the milestone that builds them. Each one gets its own small page in `docs/features/`.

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
| 13 | Page finder | Visits the app, also while logged in, to list its pages, forms and API addresses | M8 |
| 14 | Access control test | Uses two test users to see if one can read the other’s data | M8 |
| 15 | Injection tests | Safe probes for SQL injection, cross-site scripting and open redirects | M8 |
| 16 | SSRF test | Checks if the app can be tricked into opening an address we control | M8 |
| 17 | Login protection | Checks lockout, session change after login and weak tokens, with a few requests, never password guessing | M8 |

### Breacher: AWS

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 18 | Core checks | 15 checks on firewalls, IMDSv1, server roles, public storage and databases, old keys, root account, CloudTrail, GuardDuty and backups | M4 |
| 19 | Wide checks | About 45 more on RDS, Lambda, load balancers, CloudFront, snapshots, KMS, secrets, and whether servers and containers get updates | M9 |
| 20 | Permission escalation | Finds about 10 well-known ways a small role can become an administrator | M9 |
| 21 | All regions | Checks every enabled region at the same time and says which calls were denied | M9 |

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
| 26 | Secrets in code | Finds keys and passwords in files and in Git history | M6 |
| 27 | Weak packages | Compares your lock files with the public OSV vulnerability list | M6 |
| 28 | Terraform and Docker | Finds the same AWS mistakes before they are deployed | M6 |
| 29 | Pull request gate | A GitHub Action that stops a merge when a serious problem is new | M6 |

### Protector

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 30 | Fix cards | Why it matters, exact fix, what may break, how to undo, how to check | M3 |
| 31 | Fixes for your technology | Versions for Nginx, Apache, Node, Django, Rails, Laravel, AWS commands and Terraform | M3, M4 |
| 32 | Verify | Runs one check again and records before and after | M3 |
| 33 | Fix as code | Writes a Terraform or config change as a patch for you to review | M10 |
| 34 | Guided apply | Makes one AWS change after you type yes, saves the old value and can undo it. Only from the terminal, never from the website | M10 |

### Results on your computer (free)

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 35 | Terminal viewer | `ferrobreach view` opens a visual screen in the terminal: bars for each severity, a findings list with filters, and the fix for the one you select. Attack paths join in M5 | M3, M5 |
| 36 | Reports | An HTML results page with a summary, severity chart, filters, plain explanations and fixes. It opens in the browser, works offline and prints to PDF. Also JSON and SARIF for other tools. Attack path pictures join in M5 | M3 |
| 37 | Accept a risk | Hides a finding with a reason and an end date | M7 |
| 38 | Schedule and alerts | Repeats scans and sends only new problems to Slack or email | M7 |
| 39 | Compliance view | Links findings to OWASP Top 10:2025 and CIS AWS | M7 |
| 40 | Prowler import | Reads a Prowler result file and joins it with our web evidence | M11 |

### Web dashboard (Part 2, optional)

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 41 | Push to cloud | Syncs findings and statistics after a scan, only with `--push-to-cloud` and an API key. If it fails, the local scan is not affected | Web M2 |
| 42 | Push preview | Shows exactly what would be sent, and sends nothing | Web M2 |
| 43 | API keys | A key can only upload. You see it once, it has an end date, and you can cancel it at any time | Web M1, Web M3 |
| 44 | Website sign-in | Sign in with GitHub or Google. We never store a password | Web M3 |
| 45 | Dashboard | Statistics over time, findings, path picture, fix cards, history and comparison between two scans | Web M4 |
| 46 | Your data | Download everything, or delete one scan or the whole account | Web M4 |
| 47 | Paid plan | A simple on or off setting from Web M1. Real payments come last | Web M1, Web M6 |

### Added by the security review

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 48 | What was not checked | Each result is passed, problem found or **not checked**. A check that failed or was denied never counts as passed | M2, M3 |
| 49 | Private results | Only your user account can open the results file. Old scans can be deleted, and a report warns you before you share it | M3 |
| 50 | What you own | Lists everything in your AWS account that the internet can reach, and marks what was never scanned. You decide what joins `scope.toml` | M4 |
| 51 | Fix first what attackers use | Moves a weak package to the top when it is on the public [CISA list](https://www.cisa.gov/known-exploited-vulnerabilities-catalog) of weaknesses used in real attacks | M6 |
| 52 | Proof of ownership | Before active tests, you place a small code on your site or in DNS. Without it, the tool refuses | M8 |
| 53 | Signed downloads | Lets a user check that a download really comes from us, with a list of every library inside | M11 |

Left for later: other clouds, teams with several users, live monitoring, an AI assistant and a plugin system for other people’s checks.

## Technology

The terminal tool and the API are written in Rust, so they share the same code for findings. Only the dashboard uses a second language, TypeScript with React.

**Scans stay local, and only a push goes online:**

```text
PART 1, TERMINAL TOOL: on the user's computer, free, no account

  Terminal tool        you type: ferrobreach scan my-lab
        |
  Scope gate           reads scope.toml. No ticket, no test
        |
  Web checks   |   AWS checks (read only)   |   Code checks
        |
  Core                 findings, attack paths and fixes
        |
  Fix output   |   Storage (one SQLite file)   |   Viewer and reports
        |
        |  --push-to-cloud: findings only, with an API key
        v
PART 2, WEB DASHBOARD: online, optional, paid account

  React dashboard  -->  Rust API  -->  PostgreSQL
```

Only guided changes (Terminal M10) can write to AWS. The website can never start a scan, reach AWS or send a command back to the terminal tool.

### What we use and why

**Terminal tool**

| Part | Choice | Why |
| --- | --- | --- |
| Language | Rust 1.101, edition 2024 | The [current stable version](https://static.rust-lang.org/dist/channel-rust-stable.toml). The compiler itself blocks a scan without permission |
| Command line | `clap` | The usual choice for Rust commands |
| Doing many things at once | `tokio` | The AWS library needs it, and scans become fast |
| Web checks and push | `reqwest`, `rustls`, `x509-parser`, `hickory-resolver` | Web requests, HTTPS, certificates and DNS |
| Reading web pages | `scraper` | Finds links and forms |
| Speed limit | `governor` | Keeps us at five requests a second |
| Dates | `jiff` | `chrono` is no longer maintained |
| AWS | The official AWS SDK for Rust | Read-only calls, using your normal AWS login |
| Attack paths | `petgraph` | A small graph library in memory, instead of a graph database |
| Local storage | SQLite through `rusqlite` | One file on your computer, no server |
| HTML report | `askama`, with pictures drawn as SVG | One file that opens in any browser, also offline |
| Terraform reading | `hcl-rs` | Reads and changes Terraform files |
| Terminal viewer | ratatui | The well-known Rust library for screens in a terminal. Part of the same program, so there is nothing else to install |

**Online dashboard**

| Part | Choice | Why |
| --- | --- | --- |
| API | Rust with `axum` | Shares the findings code with the terminal tool, and you practise one backend language. Nest would need the same rules written twice |
| Database | PostgreSQL through `sqlx` | Users, scans and findings are closely linked. It can also block one account from reading another’s rows, which is a second lock if our code has a mistake |
| Website | React 19, TypeScript and Vite | The most useful choice for your portfolio |
| Pages and data in React | React Router and TanStack Query | Common, well-known tools |
| API description | `utoipa` | Writes the API description from the Rust code. The TypeScript types are made from it, so both sides always agree |
| Sign-in | GitHub or Google, through `oauth2` and `tower-sessions` | We never store a password |
| Running it | Docker Compose | One command starts the API, database and website on your computer |

**Tests and pictures**

| Part | Choice | Why |
| --- | --- | --- |
| Tool and API tests | `cargo test`, `wiremock`, `insta`, moto and a real PostgreSQL in Docker | moto is a pretend AWS account |
| Website tests | Vitest and Playwright | Small parts, and full visits in a browser |
| Screenshots | Playwright | Takes the guide’s pictures automatically. Only used for the docs, never shipped |

I compiled the main Rust libraries together in empty test projects: the terminal tool’s on 31 December 2026 and the API’s and the terminal viewer’s on 1 January 2027. All three work, on Linux with Rust 1.100. I have not tried the React side yet. The API test had one warning: a library we use for it still depends on `chrono`. We check that again in Web M3.

**Why moto?** LocalStack, the well-known pretend AWS, [now needs an account](https://codenote.net/en/posts/localstack-archived-oss-alternatives-comparison/). moto is free, and the first PathProof code already passed its tests on it.

### What a push sends

| Sent | Never sent |
| --- | --- |
| Findings, severity and the fix | AWS keys, passwords or any secret the tool found |
| Host names, AWS account numbers and resource names | `scope.toml` and the activity log |
| Attack paths, with proven or possible | Pages and files from your app |
| Scan time and tool version | Your source code |

The steps of a push:

1. The user creates an API key on the website and sets it as `FERROBREACH_API_KEY`. The tool never saves it, and it is never typed as part of the command, where other programs could see it.
2. The scan runs and is saved on the user’s computer first.
3. The tool removes secrets and sends the findings over HTTPS. Before the first push it shows what will be sent and asks.
4. The API checks three things: is the key valid, is the account paid, and does the upload have the right shape and size.
5. If the push fails, the scan still counts. `ferrobreach push` tries again later.

A key can only add findings to its own account. It can’t read anything, so a stolen key does not show an attacker the weaknesses. The database stores only a fingerprint of the key, never the key itself.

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
    app/               the terminal tool, reports and push
    api/               the online API (from Web M1)
  dashboard/           the React website (from Web M3)
  checks/              one text file per check: title, risk, fix, undo
  lab/                 practice apps and the pretend AWS account
  docs/                feature pages, build journal, usage guide,
                       and PROTECT-NOW.md for your own systems
```

The words of each check live in `checks/`, apart from the Rust code. You can improve an explanation or a fix without touching the program.

### Commands

```text
ferrobreach init                          create scope.toml with questions
ferrobreach check my-lab                  ask the scope gate, test nothing
ferrobreach log                           show what the tool did
ferrobreach scan my-lab                   run all allowed checks, results stay local
ferrobreach view                          see the findings in a visual screen
ferrobreach paths                         show the attack paths
ferrobreach fix FB-012                    show the fix for one finding
ferrobreach verify FB-012                 check again after the fix
ferrobreach accept FB-012                 accept a risk, with a reason and an end date
ferrobreach report --open                 make the HTML page and open it in the browser

Added in Web M2, optional, with a paid account:
ferrobreach scan my-lab --push-to-cloud   scan, then send the findings
ferrobreach push --preview                show what would be sent, send nothing
ferrobreach push                          send the last scan
```

### What `ferrobreach view` looks like

This is a sketch with made-up findings. The real screen also has colours.

```text
 Ferrobreach   my-lab   scan of 1 January 2027            8 findings
----------------------------------------------------------------------
 Critical  ###         1     Filter: [all]  web  aws  code
 High      #########   3     Search: _
 Medium    ######      2
 Low       ######      2
----------------------------------------------------------------------
 > FB-001  Critical  Redis answers without a password
   FB-002  High      The .env file is public
   FB-003  High      Login cookie has no Secure setting
----------------------------------------------------------------------
 FB-001  Why: anyone on the network can read and change the data.
         Fix: set a password, and listen only on 127.0.0.1.
----------------------------------------------------------------------
 Up/Down: choose   Enter: full fix   p: attack paths   q: quit
```

It reads the last saved scan, so it also works offline. Each severity is written as a word, not only shown as a colour. If the output goes to a file or a build server, `scan` prints a plain list instead.

### The results must be easy to understand

This is a requirement, not an extra. There are two free ways to see the same results:

|  | In the terminal | In the browser |
| --- | --- | --- |
| Command | `ferrobreach view` | `ferrobreach report --open` |
| Best for | A quick look while you work | Reading calmly, printing and showing someone else |
| What it is | A screen you control with the keyboard | One HTML file that works offline |

The HTML page shows, from top to bottom:

1. **The answer first:** how many problems there are, the worst one, and what to fix first.
2. **A severity chart:** critical, high, medium and low. Each has a colour and a word.
3. **The findings list:** with search, and filters for severity and for web, AWS or code.
4. **Each finding opened up:** what is wrong, why it matters, how to fix it with a copy button, what the fix may break and how to check it.
5. **Attack paths as pictures,** from M5.

Rules for both:

- Plain English. A security word is explained the first time it appears.
- No finding without a next step.
- The same names, order and colours in the terminal, in the HTML page and later in the React dashboard.
- The HTML page works on a phone, with the keyboard only, and in light and dark mode.

## Part 1: terminal tool milestones

Each milestone ends with something you can run. I stop after each one, and the next starts only when you say so. I have not put dates here, because the pace depends on your hours.

### Terminal M1. Foundation and safety gate (branch `m1`)

- **Build:** the project folders, `ferrobreach init`, the scope gate, test levels, speed limit, secret hiding, activity log, storage and the practice lab.
- **You learn:** structs, private fields, `Result`, and why written permission comes first.
- **Done when:** `my-lab` is allowed, `example.com` is refused, and code that skips the gate does not compile.

### Terminal M2. Breacher: the app from outside (branch `m2`)

- **Build:** ports, HTTPS and certificates, security headers and CORS, cookies, exposed files, and DNS. Every address is checked against the scope file again after a redirect or a DNS change, and every result can also be “not checked”.
- **You learn:** async Rust, how HTTPS and cookies work, and how to avoid false alarms.
- **Done when:** it finds every planted weakness in the lab and reports nothing on the repaired copy, and we know which problems ZAP finds on the lab that we miss.
- **For your real app:** with your yes, a first look at your own website.

### Terminal M3. Protector: fixes and reports (branch `m3`), version 0.1

- **Build:** fix cards for every M2 check, the first version of the terminal viewer (severity bars, findings, filters and fixes), the HTML results page, `fix`, `verify`, and reports in JSON and SARIF.
- **You learn:** traits, templates, and how to explain a risk to someone who is not technical.
- **Done when:** someone without a security background opens the HTML page and can say what the worst problem is and how to fix it. You also repair one lab weakness using only its fix card, and `verify` shows before and after.

### Terminal M4. Breacher: inside AWS (branch `m4`)

- **Build:** 15 core AWS checks with their fixes as AWS commands and Terraform, the list of what the internet can reach, and a ready-made read-only AWS policy. The policy can read settings, but not the files in S3 or the values of secrets.
- **You learn:** IAM, security groups, IMDSv2, and testing against a pretend AWS account.
- **Done when:** every check has one weak test and one safe test, all passing on moto, and a scan of an empty AWS account of yours agrees with Prowler on the same checks.
- **For your real cloud:** with your yes, a first read-only scan of your own AWS account.

### Terminal M5. Attack paths (branch `m5`)

- **Build:** the graph that joins web and AWS facts, proven or possible labels, fix this first, what if, and the path screen in the terminal viewer. The first three paths are web app to cloud keys, leaked file to account, and open database.
- **You learn:** graphs, threat modelling and how real breaches happen.
- **Done when:** one suggested fix makes a path disappear in the lab, and what if predicted it.

### Terminal M6. Code and pull requests (branch `m6`)

- **Build:** secrets in code and Git history, weak packages with the ones used in real attacks first, Terraform and Docker checks, and the GitHub Action.
- **You learn:** supply chain security and stopping problems before release.
- **Done when:** a pull request with a planted key is stopped, a clean one passes, and we have compared the results with osv-scanner and a known secret scanner.
- **For your real app:** with your yes, a scan of your own code. Your code never leaves your computer.

### Terminal M7. Watch, alert and compliance (branch `m7`)

- **Build:** scheduled scans, alerts for new problems only, a warning when a scan did not run, accepted risks with an end date, and the OWASP and CIS views.
- **You learn:** monitoring, and how companies use security standards.
- **Done when:** a new weakness sends one alert, the next scan does not send it again, and a missed scan is also reported.
- **For your real systems:** regular scans of your website, AWS account and code.

### Terminal M8. Breacher: active app tests (branch `m8`)

- **Build:** proof of ownership, the page finder with login, access control, injection, SSRF and login protection tests, with fixes in code for common frameworks.
- **You learn:** the most important parts of the OWASP Top 10, by building the test for each.
- **Done when:** it finds planted flaws in the lab, and refuses a target without permission for active tests or without proof of ownership.
- **For your real app:** first on a copy of your app with test data. On the live app only after a backup and your yes.

### Terminal M9. AWS in depth (branch `m9`), version 0.5

- **Build:** about 45 more AWS checks, permission escalation, all regions, and more attack paths that use them.
- **You learn:** how AWS permissions combine and how attackers climb from a small role.
- **Done when:** all tests pass on moto, and a full read-only scan of your own account works and is compared with Prowler.

### Terminal M10. Protector: guided changes (branch `m10`)

- **Build:** fixes written as patches, then guided apply for a short list of safe AWS changes, each with a preview, a saved old value and undo.
- **You learn:** safe automation and least privilege, because writing uses a separate AWS role.
- **Done when:** on your test account, a change is applied, checked and undone, and nothing happens without your yes.

This comes late on purpose. A tool that can change AWS is also a tool that can break it. Until then, you get the exact command or Terraform line and run it yourself.

### Terminal M11. Test everything and release (branch `m11`), version 1.0

- **Build:** Prowler import, the public comparison, signed downloads for Mac and Linux, a page for reporting a security problem in Ferrobreach, and the finished usage guide.
- **You learn:** testing a whole product, and releasing software that strangers can trust.
- **Done when:** the full test below passes, someone who has never seen the tool completes a first scan using only the guide, and you approve it.

The full test of the terminal tool:

1. Every check finds its weak example and stays quiet on the safe one.
2. Every command works on a clean Mac and a clean Linux computer.
3. Scans of your own website, AWS account and code work from start to end, each with your yes.
4. Every fix is applied in the lab, checked again and undone.
5. Broken, huge and hostile answers don’t crash the tool or trick it.
6. No serious problem is open in our own code, and a second person has looked at the scope gate and the AWS permissions.

**The gate between the two parts:** no web work starts before this test has passed.

## Part 2: web dashboard milestones

This part starts after Terminal M11. The same rules apply: one milestone at a time, and each one waits for your go-ahead. Everything runs only on your computer until Web M6.

### Web M1. API and database (branch `web-m1`)

- **Build:** the Rust API, the PostgreSQL database, accounts, API keys, the paid plan as a simple on or off setting, and a safe way to receive findings. Until Web M3, a small command creates the accounts and keys.
- **You learn:** designing an API, databases, and keeping one customer’s data away from another.
- **Done when:** a test upload is stored, a wrong key, a cancelled key and an unpaid account are refused, and one account can’t read another’s findings.

### Web M2. Sync from the terminal (branch `web-m2`)

- **Build:** `--push-to-cloud`, `push`, the preview, hiding of secrets before sending, and trying again after a failure. This becomes version 1.1 of the terminal tool.
- **You learn:** how two programs talk safely, and how to handle a bad connection.
- **Done when:** a lab scan arrives in the database exactly as the preview showed it, sending it twice does not store it twice, and a scan works the same with the API switched off.

### Web M3. React website and sign-in (branch `web-m3`)

- **Build:** the React project, sign-in with GitHub or Google, safe sessions, and a page to create and cancel API keys.
- **You learn:** React with TypeScript, and how sign-in works.
- **Done when:** you sign in, create a key, sync a scan with it, cancel the key, and the next sync is refused.

### Web M4. Dashboard (branch `web-m4`), version 0.5

- **Build:** statistics such as open problems by severity and how they change over time, findings with filters, the path picture, fix cards, scan history, comparison, and download or delete your data.
- **You learn:** showing data clearly, and defending a website against attacks such as cross-site scripting.
- **Done when:** the numbers on the website match the terminal, and a friend who is not technical can say what the worst problem is and how to fix it. This is the version to put in your portfolio, with pictures or a video.

### Web M5. Test everything (branch `web-m5`)

- **Build:** tests for the whole road from a scan to the website, and fixes for everything they find.
- **You learn:** attacking your own website, and testing it under load.
- **Done when:** the Terminal M8 tests and ZAP find nothing serious, every API address refuses another account, a large number of uploads does not break it, a backup has been restored, and a second person has tested its security.

### Web M6. Go online (branch `web-m6`), version 1.0

- **Build:** hosting, monitoring, backups, paid plans through a payment company, a privacy policy and terms. We never see or store a card number.
- **You learn:** running a real service, and answering for other people’s data.
- **Done when:** the live site passes the security test again, and a test payment turns the paid plan on and off.

Before Web M6 opens to strangers, a lawyer should check the privacy policy and terms. Hosting costs money each month. I will compare prices at the start of Web M6.

## Git and documents

### Branches

```text
Part 1, terminal tool
main   README, licence, this plan, empty docs
  m1   foundation
    m2   web checks
      m3   fixes and reports
        ...  up to m11, then merged into main as terminal-v1.0

Part 2, web dashboard
main   the finished terminal tool
  web-m1   API and database
    web-m2   sync from the terminal
      ...  up to web-m6, then merged into main as web-v1.0
```

1. After your go-ahead I make the Git repository in your folder and put the starting files on `main`.
2. `m1` starts from `main`. When it is done, you run it, ask questions and approve it.
3. I merge `m1` into `main` and tag it, so `main` always holds the last approved version. Then `m2` starts from `m1`.
4. If we find a mistake in an old milestone, we fix it there and merge it forward.

The repository stays only on your Mac until you ask for GitHub. When you do, I suggest a private repository until Terminal M11, then public. Before the API and dashboard go public, choose the licence for the API and dashboard: the current MIT licence would let anyone sell their own hosted copy.

### Documents in the repository

| File | For whom | What is inside | When it changes |
| --- | --- | --- | --- |
| `README.md` | A visitor | What the tool is, a picture, install, first scan, safety rules | Every milestone |
| `docs/features/*.md` | A curious user | One short page per feature | Together with the feature |
| `docs/BUILD-JOURNAL.md` | Anyone who wants to know how it was built | Every step in order, in plain English | Every working session |
| `docs/USAGE-GUIDE.md` | A user | Tasks with screenshots, from first scan to fixing a path | Every milestone from M1 |
| `docs/PLAN.md` | Us | A copy of this plan, with finished parts ticked | When the plan changes |
| `docs/THREAT-MODEL.md` | A security reader | How someone could attack or misuse Ferrobreach, and how we stop it | M1, M2, M4, M8, M10, M11 and every web milestone |
| docs/PROTECT-NOW.md | You | Steps to protect your own app and cloud today, and what to do in an attack | When a tool or AWS changes |

Each feature page has the same five parts: what it does, an everyday example, how it works inside, how to use it, and what it can’t do.

Each journal entry also has the same parts:

1. What we wanted
2. What we did, step by step
3. Why we chose this way, and what else we considered
4. What went wrong and how we solved it
5. How to try it yourself

### Screenshots

A small script opens the tool on the practice lab and takes every picture again. The guide therefore always matches the current version, and no real address or account appears in it. Part 1 shows the terminal and the HTML page. Website pictures start in Web M3.

## Safety, testing and risks

### Two safety rules change from the PathProof plan

PathProof only looked: it never logged in, attacked or changed anything. You now want a real breacher and protector, so two milestones go further, with limits:

- **M8 sends active tests.** They are off by default, need `level = "active"` in the scope file and proof that you own the target, use only your own test users, and stop at proof. They never delete data, guess passwords or flood a server.
- **M10 can change AWS.** Only one change at a time, only after you type yes, with a separate role and an undo.

The other rules stay:

- The practice lab comes first. Never scan a company or client system without written permission.
- [AWS allows tests](https://aws.amazon.com/security/penetration-testing/) on your own EC2, RDS, Lambda and some other services without asking. It forbids flooding and taking over S3 buckets or subdomains, so we only report those.
- Results stay on your computer. The exceptions are ones you turn on: a push to the dashboard, alerts, and the package check, which sends package names to OSV.
- The first scan of any real website, AWS account or code needs your yes. We start with the gentlest test and keep a log.
- The tool uses temporary, read-only AWS access. It never reads the files in S3 or the values of secrets.

### Rules for the online dashboard

A database of other people’s weaknesses is exactly what an attacker wants. So these rules start in Web M1, not at the end:

- The website never gets AWS access, never starts a scan and never sends a command to the terminal tool.
- Every table with customer data belongs to one account, and the database itself checks this too.
- All uploaded text is treated as dangerous. A scanned site could hide a script in its own page title to attack the dashboard.
- Keys are stored as fingerprints, have an end date and can be cancelled.
- Uploads have a size and speed limit.
- A user can download or delete all their data.
- It stays on your computer until Web M6.

### How we test

- Every check has a weak example it must report and a safe example it must not.
- Every fix is tested: apply it in the lab, check again, and the problem must be gone.
- Formatting, code warnings, all tests and known weak packages are checked on every milestone.
- Ferrobreach scans its own code from M6, and attacks its own API and website in Part 2.
- For every API address, one test signs in as another account and must be refused.
- The terminal viewer removes hidden control characters from scanned text, so a hostile site can’t play tricks on your terminal.
- The HTML page shows scanned text only as text. It never runs it, and it loads nothing from the internet.
- Each milestone with new checks is compared with a known tool on the same lab: ZAP, Prowler or osv-scanner. We write down what we missed.
- Each milestone ends with a short security review of our own new code and an updated threat model.
- Scanned sites and files are treated as hostile. Tests feed the tool broken, huge and tricky answers.

### Main risks

| Risk | What we do |
| --- | --- |
| You wait for Ferrobreach and your systems stay open | The “Protect yourself now” steps don’t need it |
| A clean report gives false confidence | Every report lists what was not checked, and we compare with known tools |
| A scan disturbs your live app | Look-only first, a speed limit, and active tests on a copy |
| Someone steals your scan results | A private file, no secrets inside, and disk encryption on your Mac |
| The plan is large for one person | Part 1 alone protects your own systems. You can stop there and still reach your goal |
| The online database is stolen | No AWS keys or secrets in it, separate accounts, security tests before Web M6, and deleting on request |
| Nobody pays for the dashboard | The free tool is useful alone, and real payments come last, after people use it |
| False alarms make people ignore the tool | Safe examples in every test, and a clear difference between proven and possible |
| The pretend AWS behaves differently from the real one | From M4 we also use an empty AWS account that belongs to you |
| A forgotten test server costs money | The M11 comparison prints a cost estimate first and deletes everything after |
| Someone attacks Ferrobreach itself, as happened to the [Trivy scanner](https://github.com/aquasecurity/trivy/security/advisories/GHSA-69fq-xp46-6x23) in March 2026 | Fixed library versions, few libraries, GitHub Actions fixed to an exact commit, and signed downloads |
| Prowler adds a feature we planned | We compare again at M11 and Web M4 and update the table |
| Someone misuses the tool | The scope gate, proof of ownership, the activity log and a clear notice in the README |

### Sources

Checked on 31 December 2026 and 1 January 2027: [Prowler README](https://github.com/prowler-cloud/prowler) and its documentation files linked above, [Prowler pricing](https://prowler.com/pricing), [AWS penetration testing policy](https://aws.amazon.com/security/penetration-testing/), [OWASP Top 10:2025](https://top10.owasp.org/2025/0x00_2025-Introduction/) and [crates.io](https://crates.io) for library versions.
