# Ferrobreach build plan

1 January 2027

Ferrobreach finds weaknesses in web apps and AWS, shows how they join into one attack, and gives the exact fix for each one. It is built in 14 milestones, and each one starts only after your go-ahead.

It has two parts:

- **The terminal tool** is free and needs no account. It scans from the user’s own computer, shows the findings in a visual screen inside the terminal, and keeps the results there.
- **The online dashboard** is optional. A user with a paid account adds `--push-to-cloud` and an API key to send the findings to a website.

**All 14 milestones**

- **M1, Foundation:** the project setup, the safety gate that allows only permitted targets, and the practice lab.
- **M2, Web app from outside:** checks for open ports, HTTPS, security headers, cookies, exposed files and DNS.
- **M3, Fixes and reports (version 0.1):** a fix for every M2 problem, a new check after you fix it, a visual screen in the terminal, and an easy HTML results page for the browser.
- **M4, Inside AWS:** 12 core AWS checks, each with its fix, using read-only access.
- **M5, Attack paths:** joins web and AWS problems into one path, draws it in the terminal and shows what to fix first.
- **M6, API and push:** the Rust API, the PostgreSQL database, API keys and `--push-to-cloud`. It runs only on your computer.
- **M7, React dashboard (version 0.5):** website sign-in, findings, attack path pictures, fixes and scan history. This is the first version for your portfolio.
- **M8, Active app tests:** tests for login, access control, injection and server-side request forgery (SSRF). Off until you allow it. We also use them to attack our own API.
- **M9, AWS in depth:** about 45 more checks, all regions, and how an attacker gains more permissions.
- **M10, Code checks:** finds secrets, weak packages, and Terraform and Docker problems, and can stop an unsafe pull request.
- **M11, Guided fixes:** makes safe AWS changes one at a time, only after your yes, with undo.
- **M12, Watch and alert:** scheduled scans, alerts for new problems, and OWASP and CIS views.
- **M13, Tool release (version 1.0):** Prowler import, a public comparison, Mac and Linux downloads, and the finished usage guide.
- **M14, Go online:** hosting, a security test, paid plans and payments for the dashboard.

M1 to M5 are the same as in the first plan. The old M6 became M6 and M7, and the later ones moved up by one number.

The "Milestones" section further down has the details: what gets built, what you learn, and when each one is done.

**How I read your message**

- “I dont want to make the application together” means you don’t want everything built at once. We finish one milestone, you check it, then we start the next.
- `Main -> m1 -> m2` means stacked branches: `m1` starts from `main`, `m2` starts from `m1`, and so on.
- “Paid account” means the hosted dashboard is a paid feature. The terminal tool and all its fixes stay free.

**Decided**

- 31 December 2026: start M1, and learn as we build. Each milestone leaves small pieces for you to write.
- 1 January 2027: results stay local by default, and pushing them online is the user’s choice. The dashboard uses React, a Rust API and PostgreSQL.
- 1 January 2027: free users can see their findings visually inside the terminal tool, with `ferrobreach view`. No account or internet is needed. They also get a real HTML page in the browser, which is the easiest one to read. Both must be easy to understand for someone without a security background. They can also run the dashboard themselves with Docker.

**Open question for you**

- [ ] **Is the hosted dashboard the only paid part?** This plan says yes.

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

Ferrobreach can be better at joining web and cloud evidence, explaining, safe fixing and simple setup. It can’t beat Prowler in every aspect. Prowler has [662 AWS checks and more than 20 providers](https://github.com/prowler-cloud/prowler), built by a company and a large community. My answer to that gap is M13: Ferrobreach imports Prowler’s results, so you get its wide coverage plus our joining and fixes.

Prowler comes in two forms: a free open source version, and Prowler Cloud at [$99 per cloud account per month](https://prowler.com/pricing). Several of its best features are only in the paid one. Its terminal tool also works without an account, and pushing results online also needs a paid plan. So that part of our design is equal to Prowler, not better.

### Where we aim to be better

| Area | Prowler today | Ferrobreach plan | Milestone |
| --- | --- | --- | --- |
| Web app testing | Checks cloud settings. I found no web app scanner in its documentation | Tests the running app: TLS, headers, cookies, exposed files, then login, access control and injection | M2, M8 |
| Proof from outside | Free: looks up your addresses in [Shodan](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/cli/tutorials/pentesting.mdx). Paid: Censys validation | Connects to your own server itself and records what answered. Free | M2, M5 |
| Attack paths | Free: [AWS graph](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/tutorials/prowler-app-attack-paths.mdx) where you choose a query. Paid: [ready-made issues with a verdict](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/tutorials/prowler-app-issues.mdx) | Paths appear without writing a query and start in the web app. Each one names the single fix that breaks most paths. Free in the terminal | M5 |
| Fixes | Free: advice, plus [fixers for some checks](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/cli/tutorials/fixer.mdx) that change the account. Paid: guided and automatic fixes, with undo for some | Every check has a fix, a warning about what may break, an undo step and a new check. For cloud and app code. Free | M3, M11 |
| Permission to test | Scans whatever account its credentials can open | Refuses any target that is not in your scope file, enforced by the Rust compiler | M1 |
| AWS access | Its web app connects to your AWS account and scans from Prowler’s servers. Its terminal tool scans locally | The website never gets AWS access. Scans always run on the user’s computer | M6 |
| Seeing what is sent | [Pushes the full scan file](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/tutorials/prowler-import-findings.mdx) after a scan | Shows exactly what would be sent, before the first push and whenever you ask | M6 |
| Setup | The terminal tool is one Python package. The [self-hosted dashboard](https://github.com/prowler-cloud/prowler/blob/master/docs/getting-started/products/prowler-app.mdx) needs PostgreSQL, Valkey, Neo4j and four components | The terminal tool is one file. The self-hosted dashboard needs only PostgreSQL, the API and the website | M7, M13 |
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

In M13 we run both tools on the same weak test account and publish the result, including where Prowler wins. That honesty will help you in an interview more than a claim to beat it everywhere.

## All features

There are 47 features, listed with the milestone that builds them. Each one gets its own small page in `docs/features/`.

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
| 18 | Core checks | 12 checks on firewalls, IMDSv1, server roles, public storage, old keys, root account and CloudTrail | M4 |
| 19 | Wide checks | About 45 more on RDS, Lambda, load balancers, CloudFront, snapshots, KMS, secrets and GuardDuty | M9 |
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
| 26 | Secrets in code | Finds keys and passwords in files and in Git history | M10 |
| 27 | Weak packages | Compares your lock files with the public OSV vulnerability list | M10 |
| 28 | Terraform and Docker | Finds the same AWS mistakes before they are deployed | M10 |
| 29 | Pull request gate | A GitHub Action that stops a merge when a serious problem is new | M10 |

### Protector

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 30 | Fix cards | Why it matters, exact fix, what may break, how to undo, how to check | M3 |
| 31 | Fixes for your technology | Versions for Nginx, Apache, Node, Django, Rails, Laravel, AWS commands and Terraform | M3, M4 |
| 32 | Verify | Runs one check again and records before and after | M3 |
| 33 | Fix as code | Writes a Terraform or config change as a patch for you to review | M11 |
| 34 | Guided apply | Makes one AWS change after you type yes, saves the old value and can undo it. Only from the terminal, never from the website | M11 |

### Results on your computer (free)

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 35 | Terminal viewer | `ferrobreach view` opens a visual screen in the terminal: bars for each severity, a findings list with filters, and the fix for the one you select. Attack paths join in M5 | M3, M5 |
| 36 | Reports | An HTML results page with a summary, severity chart, filters, plain explanations and fixes. It opens in the browser, works offline and prints to PDF. Also JSON and SARIF for other tools. Attack path pictures join in M5 | M3 |
| 37 | Accept a risk | Hides a finding with a reason and an end date | M6 |
| 38 | Schedule and alerts | Repeats scans and sends only new problems to Slack or email | M12 |
| 39 | Compliance view | Links findings to OWASP Top 10:2025 and CIS AWS | M12 |
| 40 | Prowler import | Reads a Prowler result file and joins it with our web evidence | M13 |

### Online dashboard (optional)

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 41 | Push to cloud | Sends findings after a scan, only with `--push-to-cloud` and an API key. If it fails, the local scan is not affected | M6 |
| 42 | Push preview | Shows exactly what would be sent, and sends nothing | M6 |
| 43 | API keys | A key can only upload. You see it once, it has an end date, and you can cancel it at any time | M6 |
| 44 | Website sign-in | Sign in with GitHub or Google. We never store a password | M7 |
| 45 | Dashboard | Overview, findings, path picture, fix cards, history and comparison between two scans | M7 |
| 46 | Your data | Download everything, or delete one scan or the whole account | M7 |
| 47 | Paid plan | A simple on or off setting from M6. Real payments come last | M6, M14 |

Left for later: other clouds, teams with several users, live monitoring, an AI assistant and a plugin system for other people’s checks.

## Technology

The terminal tool and the API are written in Rust, so they share the same code for findings. Only the dashboard uses a second language, TypeScript with React.

**Scans stay local, and only a push goes online:**

```text
ON THE USER'S COMPUTER: free, no account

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
ONLINE: optional, paid account

  React dashboard  -->  Rust API  -->  PostgreSQL
```

Only guided changes (M11) can write to AWS. The website can never start a scan, reach AWS or send a command back to the terminal tool.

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

I compiled the main Rust libraries together in empty test projects: the terminal tool’s on 31 December 2026 and the API’s and the terminal viewer’s on 1 January 2027. All three work, on Linux with Rust 1.100. I have not tried the React side yet. The API test had one warning: a library we use for it still depends on `chrono`. We check that again in M7.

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
    api/               the online API (from M6)
  dashboard/           the React website (from M7)
  checks/              one text file per check: title, risk, fix, undo
  lab/                 practice apps and the pretend AWS account
  docs/                feature pages, build journal, usage guide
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

Optional, with a paid account:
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

- **Build:** fix cards for every M2 check, the first version of the terminal viewer (severity bars, findings, filters and fixes), the HTML results page, `fix`, `verify`, and reports in JSON and SARIF.
- **You learn:** traits, templates, and how to explain a risk to someone who is not technical.
- **Done when:** someone without a security background opens the HTML page and can say what the worst problem is and how to fix it. You also repair one lab weakness using only its fix card, and `verify` shows before and after.

### M4. Breacher: inside AWS (branch `m4`)

- **Build:** 12 core AWS checks with their fixes as AWS commands and Terraform, plus a ready-made read-only AWS policy.
- **You learn:** IAM, security groups, IMDSv2, and testing against a pretend AWS account.
- **Done when:** every check has one weak test and one safe test, all passing on moto.

### M5. Attack paths (branch `m5`)

- **Build:** the graph that joins web and AWS facts, proven or possible labels, fix this first, what if, and the path screen in the terminal viewer. The first three paths are web app to cloud keys, leaked file to account, and open database.
- **You learn:** graphs, threat modelling and how real breaches happen.
- **Done when:** one suggested fix makes a path disappear in the lab, and what if predicted it.

### M6. API and push (branch `m6`)

- **Build:** the Rust API, the PostgreSQL database, API keys, the paid plan as a simple on or off setting, `--push-to-cloud`, the push preview and `accept`. Until M7, a small command creates the accounts and keys.
- **You learn:** designing an API, databases, and keeping one customer’s data away from another.
- **Done when:** a lab scan arrives in the database, a cancelled key and an unpaid account are refused, one account can’t read another’s findings, and a scan works the same with the API switched off.

### M7. React dashboard (branch `m7`), version 0.5

- **Build:** sign-in with GitHub or Google, a page to create and cancel keys, overview, findings with filters, the path picture, fix cards, scan history, comparison, and download or delete your data. It still runs only on your computer.
- **You learn:** React with TypeScript, safe sign-in, and defending a website against attacks such as cross-site scripting.
- **Done when:** a friend who is not technical can say what the worst problem is and how to fix it. This is the version to put in your portfolio, with pictures or a video.

### M8. Breacher: active app tests (branch `m8`)

- **Build:** the page finder with login, access control, injection, SSRF and login protection tests, with fixes in code for common frameworks.
- **You learn:** the most important parts of the OWASP Top 10, by building the test for each.
- **Done when:** it finds planted flaws in the lab, refuses a target whose scope does not allow active tests, and finds nothing serious in our own API and dashboard.

### M9. AWS in depth (branch `m9`)

- **Build:** about 45 more AWS checks, permission escalation, all regions, and more attack paths that use them.
- **You learn:** how AWS permissions combine and how attackers climb from a small role.
- **Done when:** all tests pass on moto, and a first read-only scan works on your own empty AWS account.

### M10. Code and pull requests (branch `m10`)

- **Build:** secrets in code, weak packages, Terraform and Docker checks, and the GitHub Action.
- **You learn:** supply chain security and stopping problems before release.
- **Done when:** a pull request with a planted key is stopped, and a clean one passes.

### M11. Protector: guided changes (branch `m11`)

- **Build:** fixes written as patches, then guided apply for a short list of safe AWS changes, each with a preview, a saved old value and undo.
- **You learn:** safe automation and least privilege, because writing uses a separate AWS role.
- **Done when:** on your test account, a change is applied, checked and undone, and nothing happens without your yes.

### M12. Watch, alert and compliance (branch `m12`)

- **Build:** scheduled scans, alerts for new problems only, and the OWASP and CIS views.
- **You learn:** monitoring, and how companies use security standards.
- **Done when:** a new weakness sends one alert, and the next scan does not send it again.

### M13. Prowler import and tool release (branch `m13`), version 1.0

- **Build:** Prowler import, the public comparison, ready-made downloads for Mac and Linux, and the finished usage guide.
- **You learn:** releasing software that strangers can trust.
- **Done when:** someone who has never seen the tool installs it and completes a first scan using only the guide.

### M14. Go online (branch `m14`)

- **Build:** hosting, backups, monitoring, paid plans through a payment company, a privacy policy and terms. We never see or store a card number.
- **You learn:** running a real service, and answering for other people’s data.
- **Done when:** a full security test of the live site is clean, a backup has been restored once, and a test payment turns the paid plan on and off.

Before M14 opens to strangers, a second person should test its security, and a lawyer should check the privacy policy and terms. Hosting costs money each month. I will compare prices at the start of M14.

## Git and documents

### Branches

```text
main   README, licence, this plan, empty docs
  m1   foundation
    m2   web checks
      m3   fixes and reports
        ...  up to m14
```

1. After your go-ahead I make the Git repository in your folder and put the starting files on `main`.
2. `m1` starts from `main`. When it is done, you run it, ask questions and approve it.
3. I merge `m1` into `main` and tag it, so `main` always holds the last approved version. Then `m2` starts from `m1`.
4. If we find a mistake in an old milestone, we fix it there and merge it forward.

The repository stays only on your Mac until you ask for GitHub. When you do, I suggest a private repository until v0.5, then public for your portfolio. Before it goes public, choose the licence for the API and dashboard: the current MIT licence would let anyone sell their own hosted copy.

### Documents in the repository

| File | For whom | What is inside | When it changes |
| --- | --- | --- | --- |
| `README.md` | A visitor | What the tool is, a picture, install, first scan, safety rules | Every milestone |
| `docs/features/*.md` | A curious user | One short page per feature | Together with the feature |
| `docs/BUILD-JOURNAL.md` | Anyone who wants to know how it was built | Every step in order, in plain English | Every working session |
| `docs/USAGE-GUIDE.md` | A user | Tasks with screenshots, from first scan to fixing a path | Every milestone from M1 |
| `docs/PLAN.md` | Us | A copy of this plan, with finished parts ticked | When the plan changes |
| `docs/THREAT-MODEL.md` | A security reader | How someone could attack or misuse Ferrobreach, and how we stop it | M1, M6, M7, M8, M11, M14 |

Each feature page has the same five parts: what it does, an everyday example, how it works inside, how to use it, and what it can’t do.

Each journal entry also has the same parts:

1. What we wanted
2. What we did, step by step
3. Why we chose this way, and what else we considered
4. What went wrong and how we solved it
5. How to try it yourself

### Screenshots

A small script opens the tool on the practice lab and takes every picture again. The guide therefore always matches the current version, and no real address or account appears in it. M1 to M6 show the terminal and the report. Dashboard pictures start in M7.

## Safety, testing and risks

### Two safety rules change from the PathProof plan

PathProof only looked: it never logged in, attacked or changed anything. You now want a real breacher and protector, so two milestones go further, with limits:

- **M8 sends active tests.** They are off by default, need `level = "active"` in the scope file, use only your own test users, and stop at proof. They never delete data, guess passwords or flood a server.
- **M11 can change AWS.** Only one change at a time, only after you type yes, with a separate role and an undo.

The other rules stay:

- The practice lab comes first. Never scan a company or client system without written permission.
- [AWS allows tests](https://aws.amazon.com/security/penetration-testing/) on your own EC2, RDS, Lambda and some other services without asking. It forbids flooding and taking over S3 buckets or subdomains, so we only report those.
- Results stay on your computer. The exceptions are ones you turn on: a push to the dashboard, alerts, and the package check, which sends package names to OSV.

### Rules for the online dashboard

A database of other people’s weaknesses is exactly what an attacker wants. So these rules start in M6, not at the end:

- The website never gets AWS access, never starts a scan and never sends a command to the terminal tool.
- Every table with customer data belongs to one account, and the database itself checks this too.
- All uploaded text is treated as dangerous. A scanned site could hide a script in its own page title to attack the dashboard.
- Keys are stored as fingerprints, have an end date and can be cancelled.
- Uploads have a size and speed limit.
- A user can download or delete all their data.
- It stays on your computer until M14.

### How we test

- Every check has a weak example it must report and a safe example it must not.
- Every fix is tested: apply it in the lab, check again, and the problem must be gone.
- Formatting, code warnings, all tests and known weak packages are checked on every milestone.
- Ferrobreach attacks its own API and dashboard from M8, and scans its own code from M10.
- For every API address, one test signs in as another account and must be refused.
- The terminal viewer removes hidden control characters from scanned text, so a hostile site can’t play tricks on your terminal.
- The HTML page shows scanned text only as text. It never runs it, and it loads nothing from the internet.

### Main risks

| Risk | What we do |
| --- | --- |
| The plan is large for one person, and the online part makes it larger | v0.1, v0.5 and v1.0 are each useful alone. You can stop at any of them |
| The online database is stolen | No AWS keys or secrets in it, separate accounts, security tests before M14, and deleting on request |
| Nobody pays for the dashboard | The free tool is useful alone, and real payments come last, after people use it |
| False alarms make people ignore the tool | Safe examples in every test, and a clear difference between proven and possible |
| The pretend AWS behaves differently from the real one | From M9 we also use an empty AWS account that belongs to you |
| A forgotten test server costs money | The M13 comparison prints a cost estimate first and deletes everything after |
| Prowler adds a feature we planned | We compare again at M7 and M13 and update the table |
| Someone misuses the tool | The scope gate, the activity log and a clear notice in the README |

### Sources

Checked on 31 December 2026 and 1 January 2027: [Prowler README](https://github.com/prowler-cloud/prowler) and its documentation files linked above, [Prowler pricing](https://prowler.com/pricing), [AWS penetration testing policy](https://aws.amazon.com/security/penetration-testing/), [OWASP Top 10:2025](https://top10.owasp.org/2025/0x00_2025-Introduction/) and [crates.io](https://crates.io) for library versions.
