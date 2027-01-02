# Ferrobreach build plan

1 January 2027

Ferrobreach finds weaknesses in web apps and AWS, shows how they join into one attack, and gives the exact fix for each one. Its first job is to help keep your own app and cloud safe.

We build it in this order. Each section has its own milestones:

1. **Part 1A, the terminal tool for applications (App M1 to App M10):** it checks websites, web APIs and their code. It is finished, tested and released on its own.
2. **Part 1B, the terminal tool for AWS (AWS M1 to AWS M6):** it adds the cloud to the same tool, and shows how a hole in the app leads into AWS.
3. **Part 2, the web dashboard (Web M1 to Web M6):** it is optional. A user with a paid account adds an API key, and the terminal tool then syncs its findings and statistics to a website.

The terminal tool scans from the user’s own computer and keeps the results there. It is free and needs no account. A new section starts only when the one before it has passed its full test and you approve it.

**Part 1A: application milestones**

- **App M1, Foundation:** the project setup, the safety gate that allows only permitted targets, and the practice lab. You are here.
- **App M2, Look from outside:** open ports, HTTPS, security headers, cookies, exposed files, public JavaScript and DNS. It ends with a first careful look at your own website.
- **App M3, Fixes and results (version 0.1):** a fix for every problem, a new check after you fix it, a visual screen in the terminal, and an easy HTML results page for the browser.
- **App M4, Code and packages:** leaked secrets, packages with known weaknesses, Docker images, server files, and a gate that stops an unsafe pull request.
- **App M5, Framework checks:** dangerous settings and code in React, Next.js, Node with Express, Rails, Laravel and Django. You can also add your own checks.
- **App M6, Login and access tests:** finds the pages of your app, also in React, and tests if one user can reach another user’s data.
- **App M7, Attack input tests:** safe test attacks for SQL injection, cross-site scripting, open redirects and server-side request forgery (SSRF).
- **App M8, Attack paths:** joins the problems of your app into one attack and shows what to fix first.
- **App M9, Watch and alert:** scheduled scans and alerts for new problems, because a safe app can become unsafe tomorrow. Also your GitHub settings, and a comparison of two scans.
- **App M10, Test everything and release (version 1.0):** a full test, signed Mac and Linux downloads, and the finished PDF guide.

**Part 1B: AWS milestones**

- **AWS M1, Core checks:** 15 checks with their fixes, and a list of everything you have open to the internet. It ends with a read-only scan of your own account.
- **AWS M2, Paths into the cloud:** joins app and AWS problems into one attack.
- **AWS M3, AWS in depth:** about 45 more checks, all regions, several accounts, and how an attacker gains more permissions.
- **AWS M4, Terraform and watching:** finds AWS mistakes before they go live, looks for signs of an attack, and adds AWS to the alerts.
- **AWS M5, Guided fixes:** makes safe AWS changes one at a time, only after your yes, with undo.
- **AWS M6, Test everything and release (version 2.0):** a full test, Prowler import and a public comparison.

**Part 2: web dashboard milestones**

- **Web M1, API and database:** the Rust API and the PostgreSQL database, with accounts, API keys and safe storage for findings.
- **Web M2, Sync from the terminal:** `--push-to-cloud` with an API key, and a preview of what will be sent.
- **Web M3, React website and sign-in:** login with GitHub or Google, and a page to create and cancel API keys.
- **Web M4, Dashboard (version 0.5):** statistics, findings, attack path pictures, fixes and scan history. This is the version for your portfolio.
- **Web M5, Test everything:** a full test and a security test of the API, the website and the sync.
- **Web M6, Go online (version 1.0):** hosting, backups, paid plans and payments.

**How to read the names:** every milestone is written in full: “App M4”, “AWS M4” or “Web M4”. Further down, each one has its details: what gets built, what you learn, and when it is done.

**How I read your message**

- “I dont want to make the application together” means you don’t want everything built at once. We finish one milestone, you check it, then we start the next.
- `Main -> m1 -> m2` means stacked branches: `m1` starts from `main`, `m2` starts from `m1`, and so on.
- “Paid account” means the hosted dashboard is a paid feature. The terminal tool and all its fixes stay free.

**Decided**

- 31 December 2026: start App M1, and learn as we build. Each milestone leaves small pieces for you to write.
- 1 January 2027: results stay local by default, and pushing them online is the user’s choice. The dashboard uses React, a Rust API and PostgreSQL.
- 1 January 2027: free users can see their findings visually inside the terminal tool, with `ferrobreach view`. No account or internet is needed. They also get a real HTML page in the browser, which is the easiest one to read. Both must be easy to understand for someone without a security background. They can also run the dashboard themselves with Docker.
- 1 January 2027: the main goal is that your own app and cloud are safe. Claude decides the features and the technology, and works to the standard of a senior security engineer. You still approve every new milestone, every scan of a real system and every change to AWS.
- 1 January 2027: only the hosted dashboard is paid. All checks and fixes stay free.
- 1 January 2027: three sections with their own milestones. First the terminal tool for applications, then the terminal tool for AWS, then the web dashboard. Each one is finished and tested before the next.
- 1 January 2027: compared our plan with every feature of Prowler’s terminal tool, and added ten features (59 to 68). Ferrobreach should win at protecting web applications and their path into AWS. It will not try to copy Prowler’s number of cloud checks.
- 1 January 2027: you approved the plan. Claude now writes all the code and explains it in plain English. The base code goes on main, and each milestone comes as a pull request into the branch before it.
- 1 January 2027: three PDF guides with screenshots, one for each part: applications, AWS and the web dashboard. They are kept in the docs folder.

**Open question for you**

- [ ] **Which app and cloud do you want to protect first?** I need to know what the app is built with, where it runs, and who owns the AWS account. If it belongs to your company or a client, we need their written permission before any scan. Please don’t send passwords or keys.

## Your goal: a safe app and a safe cloud

No tool can make a system completely safe. Good security has three layers, and you need all of them:

1. **Close the doors:** find known weaknesses and fix them. Ferrobreach does this.
2. **Notice a break-in:** keep logs and get alerts. AWS services do this. Ferrobreach checks that they are on.
3. **Recover:** have backups that really work, and know what to do on a bad day. Ferrobreach can check that backups exist, but only you can test one.

### Protect yourself now, before Ferrobreach is ready

Attackers won’t wait for us. These steps use tools that already exist, in order of importance. Ferrobreach checks AWS only from AWS M1, so until then this list is what protects your AWS account. Repeat step 9 every month. The details and warnings are in `docs/PROTECT-NOW.md`.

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
| App M2 | Look at your real website from outside, without attacking |
| App M3 | Explain each problem, give the fix and check it again |
| App M4 and App M5 | Check your code, your packages and your framework settings |
| App M6 and App M7 | Test login, access and input like an attacker, on a copy of your app first |
| App M8 | Show which problems join into one attack |
| App M9 | Repeat all of this and tell you when something new appears |
| AWS M1 | Read your real AWS account, without changing anything |
| AWS M2 | Show how a hole in your app leads into your cloud |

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
| Code checks come early, in App M4 | Leaked keys and old packages are common ways in |
| The API and dashboard come last, as Part 2 | They help you sell the tool. They do not make your own systems safer |
| Real scans start early, in App M2 and AWS M1 | The tool should help your real systems as soon as it can |
| The AWS part also checks GuardDuty, backups and public databases | Finding doors is not enough. You must also notice and recover |
| Every report says what was **not** checked | False confidence is one of the biggest dangers of a scanner |
| Attack tests need proof that you own the target | A line in a file can be wrong or false |
| We compare each milestone with a known tool | A new scanner misses things. We want to know what, before you trust it |

## How the application tool works

Version 1.0 works for **web applications and web APIs only**. It does not check mobile or desktop programs.

### One scan, step by step

Think of a house inspector:

1. **You give permission.** You write your website in `scope.toml`. The tool refuses everything else.
2. **It walks around the house.** It opens your website like a visitor and looks at ports, HTTPS, headers, cookies and files that should be private.
3. **It reads the building plans.** You point it to your code folder. It looks for leaked secrets, old packages and dangerous settings. The code never leaves your computer.
4. **It tries the doors.** Only if you allow it, and best on a copy of your app. It logs in as two test users and sends harmless test attacks. It stops as soon as it has proof.
5. **It joins the problems** into an attack path, such as “public `.env` file, then database password, then open database”.
6. **It shows you the result** in the terminal or in the browser: the worst problem first, in plain English.
7. **You fix it, and it checks again.** Each fix is written for your framework. `ferrobreach verify` shows before and after.

### Three ways of looking

| Way | What it needs | Which apps | From |
| --- | --- | --- | --- |
| From outside | Only the web address | Every web app. A browser also doesn’t need to know what your app is built with | App M2 |
| Inside the code | Your code folder | Secrets: every language. Packages and framework settings: see the next table | App M4, App M5 |
| Test attacks | Your permission, proof of ownership and two test users | Every web app and API that it can reach | App M6, App M7 |

### Which apps are supported in version 1.0

| Your app | From outside | Weak packages | Framework checks | Test attacks |
| --- | --- | --- | --- | --- |
| React, Next.js | Yes | Yes (npm, yarn, pnpm, bun) | Yes | Yes, mostly on the API behind it |
| Node with Express | Yes | Yes (npm, yarn, pnpm, bun) | Yes | Yes |
| Ruby on Rails | Yes | Yes (gems) | Yes | Yes |
| Laravel | Yes | Yes (Composer) | Yes | Yes |
| Django | Yes | Yes (pip, Poetry, uv) | Yes | Yes |
| Vue, Angular, Java, .NET, Go and others | Yes | Yes, if it has a common lock file | Not yet | Yes |
| WordPress | Yes | Partly. Plugins are not covered | Not yet | Yes, on a copy only |
| An API without a website | Yes | Yes | Yes, for the frameworks above | Yes, with an OpenAPI file |
| Mobile app | Only the API behind it | No | No | Only the API behind it |
| Desktop program | No | No | No | No |

GraphQL and live connections (WebSockets) are only looked at from outside in version 1.0. The report says so under “not checked”.

### What the framework checks look for

| Framework | Examples |
| --- | --- |
| React and Next.js | Secrets in settings that [go to the browser](https://vite.dev/guide/env-and-mode), such as `VITE_` and `NEXT_PUBLIC_`. HTML from a user shown with `dangerouslySetInnerHTML`. Login tokens in local storage |
| Node with Express | Rules that let any website read your data, missing security headers, user input in SQL, `eval` or system commands |
| Rails | CSRF protection switched off, `html_safe` and `raw` on user input, `permit!`, HTTPS not forced, `master.key` in Git ([Rails guide](https://guides.rubyonrails.org/security.html)) |
| Laravel | `APP_DEBUG=true` on a live site, unescaped `{!! !!}`, unprotected models, user input in raw SQL, missing CSRF protection ([OWASP guide](https://cheatsheetseries.owasp.org/cheatsheets/Laravel_Cheat_Sheet.html)) |
| Django | `DEBUG = True`, open `ALLOWED_HOSTS`, `mark_safe` on user input, `csrf_exempt`, a secret key in the code |

These checks find well-known mistakes. They can’t understand your whole program, so most of these findings are marked “possible”. The test attacks can then turn “possible” into “proven”.

### How it sees the pages of a React app

A React page is almost empty until the browser runs its JavaScript. A simple scanner sees nothing there. So App M6 finds pages and API addresses in three ways:

1. **A real browser.** The tool opens your app in the Chrome on your computer, without a window, logs in as a test user and follows the links. It notes every API call that the app makes.
2. **An OpenAPI file.** If your API has one, the tool reads the list of addresses from it.
3. **A recording.** You click through your app and save the traffic from the browser (a HAR file). The tool removes cookies and passwords from it first.

The browser may only visit addresses in your scope file. If Chrome is missing, the report says “not checked”. The real danger in a React app is usually in the API behind it, because that is where the data lives. That is where most test attacks go.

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

Ferrobreach can be better at joining web and cloud evidence, explaining, safe fixing and simple setup. It can’t beat Prowler in every aspect. Prowler has [662 AWS checks and more than 20 providers](https://github.com/prowler-cloud/prowler), built by a company and a large community. My answer to that gap is AWS M6: Ferrobreach imports Prowler’s results, so you get its wide coverage plus our joining and fixes.

Prowler comes in two forms: a free open source version, and Prowler Cloud at [$99 per cloud account per month](https://prowler.com/pricing). Several of its best features are only in the paid one. Its terminal tool also works without an account, and pushing results online also needs a paid plan. So that part of our design is equal to Prowler, not better.

### Where we aim to be better

| Area | Prowler today | Ferrobreach plan | Milestone |
| --- | --- | --- | --- |
| Web app testing | Checks cloud settings. I found no web app scanner in its documentation | Tests the running app: TLS, headers, cookies, exposed files, then login, access control and injection | App M2 to App M7 |
| Proof from outside | Free: looks up your addresses in [Shodan](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/cli/tutorials/pentesting.mdx). Paid: Censys validation | Connects to your own server itself and records what answered. Free | App M2, AWS M2 |
| Attack paths | Free: [AWS graph](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/tutorials/prowler-app-attack-paths.mdx) where you choose a query, in its web app and not in its terminal tool. Paid: [ready-made issues with a verdict](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/tutorials/prowler-app-issues.mdx) | Paths appear without writing a query and start in the web app. Each one names the single fix that breaks most paths. Free in the terminal | App M8, AWS M2 |
| Fixes | Free: advice, plus [fixers for some checks](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/cli/tutorials/fixer.mdx) that change the account. Paid: guided and automatic fixes, with undo for some | Every check has a fix, a warning about what may break, an undo step and a new check. For cloud and app code. Free | App M3, AWS M5 |
| Permission to test | Scans whatever account its credentials can open | Refuses any target that is not in your scope file, enforced by the Rust compiler | App M1 |
| AWS access | Its web app connects to your AWS account and scans from Prowler’s servers. Its terminal tool scans locally | The website never gets AWS access. Scans always run on the user’s computer | Web M1 |
| Seeing what is sent | [Pushes the full scan file](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/tutorials/prowler-import-findings.mdx) after a scan | Shows exactly what would be sent, before the first push and whenever you ask | Web M2 |
| Setup | The terminal tool is one Python package. The [self-hosted dashboard](https://github.com/prowler-cloud/prowler/blob/master/docs/getting-started/products/prowler-app.mdx) needs PostgreSQL, Valkey, Neo4j and four components | The terminal tool is one file. The self-hosted dashboard needs only PostgreSQL, the API and the website | App M10, Web M4 |
| Plain language | Written for security teams | Written for a developer with no security background | All |
| Checks of your own app code | I found no checks for React, Rails, Laravel or Django code in its documentation | Finds dangerous code and settings in six frameworks and writes the fix for that framework | App M5 |
| Showing progress | I found no before-and-after report in its terminal guides | A repair report you can give to a client, and a comparison of two scans. Free in the terminal | App M3, App M9 |

### Where we match the basics

On 1 January 2027 I went through the options and guides of Prowler’s terminal tool one by one. “Same” means you can do the same job with both. Our version often covers less.

| Prowler’s terminal tool | Ferrobreach | Result | Milestone |
| --- | --- | --- | --- |
| [Choose checks](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/cli/tutorials/misc.mdx) by name, severity, service or category | Choose checks by name, severity or group | Same | App M2 |
| [Reports](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/cli/tutorials/reporting.mdx) in HTML, CSV and JSON. SARIF only for infrastructure code | HTML, CSV, JSON and SARIF for every kind of finding | Better | App M3 |
| Fixers for some checks | Every finding has a fix, an undo step and a new check. AWS changes with a yes each time | Better | App M3, AWS M5 |
| An error code that stops a build | The same, plus a ready GitHub Action | Same | App M4 |
| [Container images](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/providers/image/getting-started-image.mdx), also a whole image store, through the tool Trivy | Images on your own computer. Debian, Ubuntu and Alpine first | Smaller | App M4 |
| Your own checks, written in Python | Your own checks, written in a small text file that can’t run programs | Simpler and safer, but less powerful | App M5 |
| Hide known findings (mute list) | Accept a risk, with a reason and an end date | Same | App M9 |
| [Settings file](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/cli/tutorials/configuration_file.mdx) for limits and severities | Your own settings in one file | Same | App M9 |
| 24 checks of GitHub settings | The most important ones | Smaller | App M9 |
| Slack summary | Slack or email, only for new problems | Better | App M9 |
| Install with Python, Homebrew or Docker | One file, Homebrew or Docker | Same | App M10 |
| List of AWS resources | What you own, with a focus on what the internet can reach | Smaller | AWS M1 |
| [Several AWS accounts](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/providers/aws/multiaccount.mdx), regions, tags and single resources | All of these | Same | AWS M3 |
| Secrets in AWS settings, such as Lambda | The most common places | Smaller | AWS M3 |
| [Signs of an attack](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/providers/aws/threat-detection.mdx) in CloudTrail | The same idea, with fewer patterns | Smaller | AWS M4 |
| Infrastructure code: Terraform, CloudFormation, Kubernetes, Helm and Ansible | Terraform only | Smaller | AWS M4 |
| The OCSF format, which other security tools read | Import and export | Same | AWS M6 |
| Push results to the online dashboard | The same, with a preview first | Better | Web M2 |

**What we leave out on purpose:**

- **Security Hub and saving reports to S3:** both would need permission to write to AWS. A build server can copy the report file instead.
- **Testing if a found key still works:** this means logging in with that key. We tell you to replace every leaked key, working or not.
- **Attack tests for AI models:** Prowler uses another tool, promptfoo, for this. You can run it directly.

### Where Prowler stays ahead

| Area | Prowler | Our honest position |
| --- | --- | --- |
| Number of checks | 662 for AWS | None for AWS in v1.0, and about 60 in v2.0, chosen because they appear in real attack paths |
| Other clouds | Azure, Google Cloud, Kubernetes, Microsoft 365 and more | AWS only, from v2.0 |
| Compliance | 50 AWS frameworks | OWASP Top 10 and CIS AWS only |
| Permission attack research | Dozens of ready AWS privilege escalation queries | About 10 of the best known techniques |
| Watching changes live | [Paid feature](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/tutorials/prowler-cloud-realtime.mdx) that reacts within minutes | Scheduled scans only |
| Teams | Users, roles and single sign-on | One person per account. Teams after v1.0 |
| Trust | Years of real use | New. Our public test results have to earn it |
| Free local dashboard | [One command](https://github.com/prowler-cloud/prowler/blob/master/docs/user-guide/cli/tutorials/dashboard.mdx) opens a local website with charts and many filters | A terminal screen and an HTML report. Simpler, but no local website is left running |

In AWS M6 we run both tools on the same weak test account and publish the result, including where Prowler wins. That honesty will help you in an interview more than a claim to beat it everywhere.

## All features

There are 68 features: 48 for applications, 13 for AWS and 7 for the web dashboard. A number never changes, so newer features have the numbers 59 to 68. Each one gets its own small page in `docs/features/`.

### Application: safety and base

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 1 | Scope gate | Refuses any website or AWS account that is not in `scope.toml`, or whose permission date has passed | App M1 |
| 2 | Test levels | Three levels per target: look only, active tests, apply fixes. The default is look only | App M1 |
| 3 | Speed limit | At most five web requests a second to one host | App M1 |
| 4 | Secret hiding | Never saves or prints a password or key it finds, only where it was | App M1 |
| 5 | Activity log | Records every request and AWS call the tool made, so you can show what you did | App M1 |
| 6 | Practice lab | Starts weak apps on your computer with one command. Small samples for each framework join in App M5 | App M1, App M5 |
| 7 | Proof of ownership | Before active tests, you place a small code on your site or in DNS. Without it, the tool refuses | App M6 |
| 59 | Choose checks | Lists all checks, and runs or skips them by name, severity or group. A skipped check is shown as “not checked”, never as passed | App M2 |
| 65 | Your own settings | Changes limits and severities in one file, such as a warning 30 days before a certificate ends. It can’t switch off the scope gate, the speed limit or secret hiding | App M9 |

### Application: look from outside

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 8 | Open ports | Finds databases, SSH and admin ports that answer | App M2 |
| 9 | HTTPS and certificates | Finds missing redirects, old TLS versions and certificates that are wrong or near expiry | App M2 |
| 10 | Security headers and CORS | Finds missing protections and rules that let any website read your data | App M2 |
| 11 | Cookies | Finds login cookies without Secure, HttpOnly or SameSite | App M2 |
| 12 | Exposed files | Finds public `.env`, `.git`, backups and debug pages, without false alarms from custom 404 pages | App M2 |
| 13 | Public JavaScript | Looks in the JavaScript that your site sends to everyone for keys and for source code that should be private | App M2 |
| 14 | DNS | Finds forgotten subdomains and missing email protection (SPF, DMARC) | App M2 |

### Application: look inside the code

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 15 | Secrets in code | Finds keys and passwords in files and in Git history, in every language | App M4 |
| 16 | Weak packages | Compares your lock files with the public OSV list: npm, gems, Composer, Python, Java, .NET, Go and Rust | App M4 |
| 17 | Fix first what attackers use | Moves a weak package to the top when it is on the public [CISA list](https://www.cisa.gov/known-exploited-vulnerabilities-catalog) of weaknesses used in real attacks | App M4 |
| 18 | Docker and server files | Finds dangerous settings in Dockerfiles, Compose, Nginx, Apache and GitHub workflow files | App M4 |
| 19 | Pull request gate | A GitHub Action that stops a merge when a serious problem is new | App M4 |
| 20 | Framework checks | Finds dangerous settings and code in React, Next.js, Express, Rails, Laravel and Django | App M5 |
| 60 | Container images | Finds weak system packages and secrets inside a Docker image on your computer. Debian, Ubuntu and Alpine first | App M4 |
| 61 | Your own checks | You write a check in a small text file: a page to open or a code pattern to find, and its fix. It can’t run programs or leave your scope file | App M5 |
| 62 | GitHub settings | Checks two-step login, branch protection, secret scanning and workflow permissions of your repository, with a read-only key | App M9 |

### Application: test attacks

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 21 | Page finder | Finds pages, forms and API addresses with a real browser, an OpenAPI file or a recording, also while logged in | App M6 |
| 22 | Access control test | Uses two test users to see if one can read the other’s data | App M6 |
| 23 | Login protection | Checks lockout, session change after login and weak tokens, with a few requests, never password guessing | App M6 |
| 24 | Injection tests | Safe probes for SQL injection, cross-site scripting and open redirects | App M7 |
| 25 | SSRF test | Checks if the app can be tricked into opening an address we control | App M7 |

### Application: join and fix

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 26 | Attack paths | Joins problems from outside, from the code and from test attacks into a path an attacker could follow | App M8 |
| 27 | Proven or possible | Says what the tool saw itself and what it assumes | App M2, App M8 |
| 28 | Fix this first | Finds the one fix that breaks the most paths | App M8 |
| 29 | What if | Shows which paths disappear before you change anything | App M8 |
| 30 | Fix cards | Why it matters, exact fix, what may break, how to undo, how to check | App M3 |
| 31 | Fixes for your technology | Versions for Nginx, Apache, React, Next.js, Node, Rails, Laravel and Django. AWS commands and Terraform join later | App M3, App M5, AWS M1 |
| 32 | Verify | Runs one check again and records before and after | App M3 |
| 33 | Fix as a patch | Writes a config change as a patch for you to review. Terraform joins later | App M5, AWS M4 |

### Application: see and share results

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 34 | Terminal viewer | `ferrobreach view` opens a visual screen in the terminal: bars for each severity, a findings list with filters, and the fix for the one you select. Attack paths join in App M8 | App M3, App M8 |
| 35 | Reports | An HTML results page with a summary, severity chart, filters, plain explanations and fixes. It opens in the browser, works offline and prints to PDF. Also CSV for a spreadsheet, and JSON and SARIF for other tools. Attack path pictures join in App M8 | App M3, App M8 |
| 36 | What was not checked | Each result is passed, problem found or **not checked**. A check that failed or was denied never counts as passed | App M2, App M3 |
| 37 | Private results | Only your user account can open the results file. Old scans can be deleted, and a report warns you before you share it | App M3 |
| 38 | Accept a risk | Hides a finding with a reason and an end date | App M9 |
| 39 | Schedule and alerts | Repeats scans and sends only new problems to Slack or email | App M9 |
| 40 | OWASP view | Links findings to OWASP Top 10:2025 | App M9 |
| 41 | Signed downloads | Lets a user check that a download really comes from us, with a list of every library inside. Also through Homebrew and as a Docker image | App M10 |
| 63 | Repair report | Shows what was found, what was fixed and when it was checked again. You can give it to a client | App M3 |
| 64 | Compare two scans | Shows in the terminal what is new, what is fixed and what is still open | App M9 |

### AWS (Part 1B)

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 42 | Core checks | 15 checks on firewalls, IMDSv1, server roles, public storage and databases, old keys, root account, CloudTrail, GuardDuty and backups | AWS M1 |
| 43 | What you own | Lists everything in your AWS account that the internet can reach, and marks what was never scanned. You decide what joins `scope.toml` | AWS M1 |
| 44 | Paths into the cloud | Joins app and AWS problems, such as SSRF in the app that gives away the server’s AWS keys | AWS M2 |
| 45 | Wide checks | About 45 more on RDS, Lambda, load balancers, CloudFront, snapshots, KMS, secrets, and whether servers and containers get updates | AWS M3 |
| 46 | Permission escalation | Finds about 10 well-known ways a small role can become an administrator | AWS M3 |
| 47 | All regions | Checks every enabled region at the same time and says which calls were denied. You can also choose regions, tags or single resources | AWS M3 |
| 48 | Terraform | Finds the same AWS mistakes before they go live | AWS M4 |
| 49 | AWS in alerts and CIS view | Adds AWS to the scheduled scans, and links findings to CIS AWS | AWS M4 |
| 50 | Guided apply | Makes one AWS change after you type yes, saves the old value and can undo it. Only from the terminal, never from the website | AWS M5 |
| 51 | Prowler import | Reads a Prowler result file and joins it with our web evidence. Our findings can also be saved in the same format (OCSF) | AWS M6 |
| 66 | Several accounts | Scans several AWS accounts in one run, with read-only roles and two-step login. Each account must be in your scope file | AWS M3 |
| 67 | Secrets in AWS settings | Finds passwords in Lambda settings, server start scripts and container definitions. It reports the place, never the value | AWS M3 |
| 68 | Signs of an attack | Searches the CloudTrail history for someone who explores your account or gives themselves more permissions. It does not replace GuardDuty | AWS M4 |

### Web dashboard (Part 2, optional)

| # | Feature | What it does | Milestone |
| --- | --- | --- | --- |
| 52 | Push to cloud | Syncs findings and statistics after a scan, only with `--push-to-cloud` and an API key. If it fails, the local scan is not affected | Web M2 |
| 53 | Push preview | Shows exactly what would be sent, and sends nothing | Web M2 |
| 54 | API keys | A key can only upload. You see it once, it has an end date, and you can cancel it at any time | Web M1, Web M3 |
| 55 | Website sign-in | Sign in with GitHub or Google. We never store a password | Web M3 |
| 56 | Dashboard | Statistics over time, findings, path picture, fix cards, history and comparison between two scans | Web M4 |
| 57 | Your data | Download everything, or delete one scan or the whole account | Web M4 |
| 58 | Paid plan | A simple on or off setting from Web M1. Real payments come last | Web M1, Web M6 |

Left for later: other clouds, framework checks for Vue, Angular, WordPress, Java and .NET, deeper GraphQL tests, mobile apps, teams with several users, live monitoring, an AI assistant, and a plugin system for other people’s checks.

## Technology

The terminal tool and the API are written in Rust, so they share the same code for findings. Only the dashboard uses a second language, TypeScript with React.

**Scans stay local, and only a push goes online:**

```text
PART 1, TERMINAL TOOL: on the user's computer, free, no account

  Terminal tool        you type: ferrobreach scan my-lab
        |
  Scope gate           reads scope.toml. No ticket, no test
        |
  Part 1A: web checks and code checks   |   Part 1B: AWS checks (read only)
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

Only guided changes (AWS M5) can write to AWS. The website can never start a scan, reach AWS or send a command back to the terminal tool.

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
| Reading code | tree-sitter | Understands JavaScript, TypeScript, Ruby, PHP and Python, so a word in a comment is not a false alarm |
| React pages | chromiumoxide, with the Chrome on your computer | Runs the JavaScript of a page, as a visitor’s browser does. We don’t ship a browser |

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

I compiled the main Rust libraries together in empty test projects: the terminal tool’s on 31 December 2026 and the API’s and the terminal viewer’s on 1 January 2027. All three work, on Linux with Rust 1.100. On 1 January 2027 the code reader also understood a small sample in each of its five languages, and the browser library compiled. I have not yet opened a real page with it, and I have not tried the dashboard’s React side. The API test had one warning: a library we use for it still depends on `chrono`. We check that again in Web M3.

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
ferro_breach/
  README.md            what it is, install, first scan
  scope.example.toml   a sample permission file
  crates/
    core/              scope gate, findings, attack paths, fixes, storage
    web/               checks from outside and test attacks
    aws/               AWS checks (from AWS M1)
    code/              code, package and framework checks (from App M4)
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
ferrobreach checks                        list every check
ferrobreach scan my-lab                   run all allowed checks, results stay local
ferrobreach scan my-lab --only cookies    run only these checks (also --skip, --severity)
ferrobreach scan my-shop --only code      look only at the code, packages and images
ferrobreach scan my-shop --fail-on high   for a build server: an error when a problem is new
ferrobreach scan my-shop --offline        use the saved lists of weak packages
ferrobreach view                          see the findings in a visual screen
ferrobreach paths                         show the attack paths
ferrobreach fix FB-012                    show the fix for one finding
ferrobreach verify FB-012                 check again after the fix
ferrobreach compare                       what is new, fixed or still open since the last scan
ferrobreach accept FB-012                 accept a risk, with a reason and an end date
ferrobreach report --open                 make the HTML page and open it in the browser
ferrobreach report --repaired             make the repair report
ferrobreach report --format csv           make a spreadsheet (also json and sarif)
ferrobreach delete my-lab                 delete the saved results of a target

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
5. **Attack paths as pictures,** from App M8.

Rules for both:

- Plain English. A security word is explained the first time it appears.
- No finding without a next step.
- The same names, order and colours in the terminal, in the HTML page and later in the React dashboard.
- The HTML page works on a phone, with the keyboard only, and in light and dark mode.

## Part 1A: application milestones

Each milestone ends with something you can run. I stop after each one, and the next starts only when you say so. I have not put dates here, because the pace depends on your hours.

### App M1. Foundation and safety gate (branch `m1`)

- **Build:** the project folders, `ferrobreach init`, the scope gate, test levels, speed limit, secret hiding, activity log, storage and the practice lab.
- **You learn:** structs, private fields, `Result`, and why written permission comes first.
- **Done when:** `my-lab` is allowed, `example.com` is refused, and code that skips the gate does not compile.

### App M2. Look from outside (branch `m2`)

- **Build:** ports, HTTPS and certificates, security headers and CORS, cookies, exposed files, public JavaScript and DNS, and a way to choose which checks run. Every address is checked against the scope file again after a redirect or a DNS change, and every result can also be “not checked”.
- **You learn:** async Rust, how HTTPS and cookies work, and how to avoid false alarms.
- **Done when:** it finds every planted weakness in the lab and reports nothing on the repaired copy, and we know which problems ZAP finds on the lab that we miss.
- **For your real app:** with your yes, a first look at your own website.

### App M3. Fixes and results (branch `m3`), version 0.1

- **Build:** fix cards for every App M2 check, the first version of the terminal viewer (severity bars, findings, filters and fixes), the HTML results page, `fix`, `verify`, reports in JSON, SARIF and CSV, the repair report, and the first PDF guide.
- **You learn:** traits, templates, and how to explain a risk to someone who is not technical.
- **Done when:** someone without a security background opens the HTML page and can say what the worst problem is and how to fix it. You also repair one lab weakness using only its fix card, and `verify` shows before and after.

### App M4. Code and packages (branch `m4`)

- **Build:** secrets in code and Git history, weak packages with the ones used in real attacks first, Docker, server and GitHub workflow files, container images, and the GitHub Action.
- **You learn:** supply chain security, and stopping problems before release.
- **Done when:** a pull request with a planted key is stopped, a clean one passes, and we have compared the results with osv-scanner and a known secret scanner on npm, gem, Composer and Python projects and on one container image.
- **For your real app:** with your yes, a scan of your own code. Your code never leaves your computer.

### App M5. Framework checks (branch `m5`)

- **Build:** the checks and fixes for React, Next.js, Express, Rails, Laravel and Django, and a small weak app and a repaired copy for each of them. We start with the framework of your own app. The rules live in text files, and you can add your own checks in the same way.
- **You learn:** how each framework protects its users, and how programmers switch that protection off by mistake.
- **Done when:** every check finds its weak sample and stays quiet on the repaired one, and we have compared the Rails results with Brakeman and the others with Semgrep.

### App M6. Login and access tests (branch `m6`)

- **Build:** proof of ownership, the page finder with a real browser, OpenAPI files and recordings, login as two test users, the access control test and the login protection test.
- **You learn:** how sessions work, and why broken access control is number one in the OWASP Top 10.
- **Done when:** it finds the pages of a React app in the lab, it proves that one test user can read another’s data in the weak app but not in the repaired one, and it refuses a target without permission or proof of ownership.
- **For your real app:** first on a copy of your app with test data. On the live app only after a backup and your yes.

### App M7. Attack input tests (branch `m7`)

- **Build:** safe probes for SQL injection, cross-site scripting, open redirects and SSRF, with the fix in the code of each supported framework.
- **You learn:** how these attacks work, by building the test for each.
- **Done when:** it finds the planted flaws in the lab and in OWASP Juice Shop, changes no data, and stays quiet on the repaired apps.

### App M8. Attack paths in the app (branch `m8`)

- **Build:** the graph that joins the findings, proven or possible labels, fix this first, what if, and the path picture in the viewer and the HTML page. The first three paths are: exposed file to open database, cross-site scripting with an unsafe cookie to a stolen login, and a debug page with a leaked secret key to a false login.
- **You learn:** graphs, threat modelling and how real breaches happen.
- **Done when:** one suggested fix makes a path disappear in the lab, and what if predicted it.

### App M9. Watch and alert (branch `m9`)

- **Build:** scheduled scans, alerts for new problems only, a warning when a scan did not run, accepted risks with an end date, a comparison of two scans, your own settings, the GitHub settings check and the OWASP view.
- **You learn:** monitoring, and how companies use security standards.
- **Done when:** a new weakness sends one alert, the next scan does not send it again, and a missed scan is also reported.

### App M10. Test everything and release (branch `m10`), version 1.0

- **Build:** signed downloads for Mac and Linux, Homebrew, a Docker image, a page for reporting a security problem in Ferrobreach, and the finished PDF guide for applications.
- **You learn:** testing a whole product, and releasing software that strangers can trust.
- **Done when:** the full test below passes, someone who has never seen the tool completes a first scan using only the guide, and you approve it.

The full test of the application tool:

1. Every check finds its weak example and stays quiet on the safe one.
2. A full scan works on one sample app for each supported framework.
3. Every command works on a clean Mac and a clean Linux computer.
4. A scan of your own website and code works from start to end, with your yes.
5. Every fix is applied in the lab, checked again and undone.
6. Broken, huge and hostile answers don’t crash the tool or trick it.
7. No serious problem is open in our own code, and a second person has looked at the scope gate.

**The gate:** no AWS work starts before this test has passed.

## Part 1B: AWS milestones

This section adds the cloud to the same tool. The commands, the scope file and the results page stay the same.

### AWS M1. Core checks (branch `aws-m1`)

- **Build:** 15 core AWS checks with their fixes as AWS commands and Terraform, the list of what the internet can reach, and a ready-made read-only AWS policy. The policy can read settings, but not the files in S3 or the values of secrets.
- **You learn:** IAM, security groups, IMDSv2, and testing against a pretend AWS account.
- **Done when:** every check has one weak test and one safe test, all passing on moto, and a scan of an empty AWS account of yours agrees with Prowler on the same checks.
- **For your real cloud:** with your yes, a first read-only scan of your own AWS account.

### AWS M2. Paths into the cloud (branch `aws-m2`)

- **Build:** attack paths that start in the app and end in AWS. The first three are: SSRF to the server’s AWS keys, a leaked AWS key to your account, and a public database with a known password.
- **You learn:** how attackers move from a website into a cloud account.
- **Done when:** one suggested fix, in the app or in AWS, makes a path disappear in the lab.

### AWS M3. AWS in depth (branch `aws-m3`)

- **Build:** about 45 more AWS checks, permission escalation, secrets in AWS settings, all regions, several accounts in one run, and more attack paths that use them.
- **You learn:** how AWS permissions combine and how attackers climb from a small role.
- **Done when:** all tests pass on moto, and a full read-only scan of your own account works and is compared with Prowler.

### AWS M4. Terraform and watching (branch `aws-m4`)

- **Build:** Terraform checks, fixes as Terraform patches, AWS in the scheduled scans and the pull request gate, signs of an attack in CloudTrail, and the CIS view.
- **You learn:** how to describe a cloud in code, and how to stop a mistake before it goes live.
- **Done when:** an unsafe Terraform change is stopped in a pull request, and a new AWS weakness sends one alert.

### AWS M5. Guided changes (branch `aws-m5`)

- **Build:** guided apply for a short list of safe AWS changes, each with a preview, a saved old value and undo.
- **You learn:** safe automation and least privilege, because writing uses a separate AWS role.
- **Done when:** on your test account, a change is applied, checked and undone, and nothing happens without your yes.

This comes late on purpose. A tool that can change AWS is also a tool that can break it. Until then, you get the exact command or Terraform line and run it yourself.

### AWS M6. Test everything and release (branch `aws-m6`), version 2.0

- **Build:** Prowler import, export in the OCSF format, the public comparison, and the finished PDF guide for AWS.
- **You learn:** comparing your work honestly with a well-known tool.
- **Done when:** the full test from App M10 passes again with AWS included, every guided change was undone once, a second person has looked at the AWS permissions, and you approve it.

**The gate:** no web dashboard work starts before this test has passed.

## Part 2: web dashboard milestones

This part starts after AWS M6. The same rules apply: one milestone at a time, and each one waits for your go-ahead. Everything runs only on your computer until Web M6.

### Web M1. API and database (branch `web-m1`)

- **Build:** the Rust API, the PostgreSQL database, accounts, API keys, the paid plan as a simple on or off setting, and a safe way to receive findings. Until Web M3, a small command creates the accounts and keys.
- **You learn:** designing an API, databases, and keeping one customer’s data away from another.
- **Done when:** a test upload is stored, a wrong key, a cancelled key and an unpaid account are refused, and one account can’t read another’s findings.

### Web M2. Sync from the terminal (branch `web-m2`)

- **Build:** `--push-to-cloud`, `push`, the preview, hiding of secrets before sending, and trying again after a failure. This becomes version 2.1 of the terminal tool.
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
- **Done when:** our own test attacks (App M6 and App M7) and ZAP find nothing serious, every API address refuses another account, a large number of uploads does not break it, a backup has been restored, and a second person has tested its security.

### Web M6. Go online (branch `web-m6`), version 1.0

- **Build:** hosting, monitoring, backups, paid plans through a payment company, a privacy policy, terms, and the finished PDF guide for the dashboard. We never see or store a card number.
- **You learn:** running a real service, and answering for other people’s data.
- **Done when:** the live site passes the security test again, and a test payment turns the paid plan on and off.

Before Web M6 opens to strangers, a lawyer should check the privacy policy and terms. Hosting costs money each month. I will compare prices at the start of Web M6.

## Git and documents

### Branches

```text
Part 1A, application
main   the base code, then every approved milestone
  m1   App M1, foundation             pull request into main
    m2   App M2, look from outside    pull request into m1
      m3   App M3, fixes and results  pull request into m2
        ...  up to m10, tagged v1.0

Part 1B, AWS
main   the finished application tool
  aws-m1   core checks
    ...  up to aws-m6, tagged v2.0

Part 2, web dashboard
main   the finished terminal tool
  web-m1   API and database
    ...  up to web-m6, tagged web-v1.0
```

1. The Git repository is in your folder, with the base code on `main`.
2. `m1` starts from `main`. When it is done, I open a pull request. You run it, ask questions and approve it.
3. I merge `m1` into `main` and tag it, so `main` always holds the last approved version. Then `m2` starts from `m1`.
4. If we find a mistake in an old milestone, we fix it there and merge it forward.

The GitHub repository is public, as you chose on 1 January 2027. So nothing private ever goes into it: no real targets, results, keys or client names. Before the API and dashboard go public, choose the licence for the API and dashboard: the current MIT licence would let anyone sell their own hosted copy.

### Documents in the repository

| File | For whom | What is inside | When it changes |
| --- | --- | --- | --- |
| `README.md` | A visitor | What the tool is, a picture, install, first scan, safety rules | Every milestone |
| `docs/features/*.md` | A curious user | One short page per feature | Together with the feature |
| `docs/BUILD-JOURNAL.md` | Anyone who wants to know how it was built | Every step in order, in plain English | Every working session |
| `docs/USAGE-GUIDE.md` | A user | Tasks with screenshots, from first scan to fixing a path | Every milestone from App M1 |
| `docs/PLAN.md` | Us | A copy of this plan, with finished parts ticked | When the plan changes |
| `docs/THREAT-MODEL.md` | A security reader | How someone could attack or misuse Ferrobreach, and how we stop it | Every milestone that adds a new danger |
| docs/PROTECT-NOW.md | You | Steps to protect your own app and cloud today, and what to do in an attack | When a tool or AWS changes |

Each feature page has the same five parts: what it does, an everyday example, how it works inside, how to use it, and what it can’t do.

Each journal entry also has the same parts:

1. What we wanted
2. What we did, step by step
3. Why we chose this way, and what else we considered
4. What went wrong and how we solved it
5. How to try it yourself

### Screenshots

A small script opens the tool on the practice lab and takes every picture again. The guide therefore always matches the current version, and no real address or account appears in it. Parts 1A and 1B show the terminal and the HTML page. Website pictures start in Web M3.

### The three PDF guides

Each part gets one complete PDF guide. It explains in plain English how that part works, and shows every step with screenshots.

| Guide | Part | First version | Finished in |
| --- | --- | --- | --- |
| `docs/guides/applications.pdf` | 1A, applications | App M3 | App M10 |
| `docs/guides/aws.pdf` | 1B, AWS | AWS M1 | AWS M6 |
| `docs/guides/web-dashboard.pdf` | 2, web dashboard | Web M4 | Web M6 |

Each guide has the same chapters: what this part does, how it works inside, how to install it, the first scan or sign-in, every feature with a picture, how to read and fix a problem, what it can’t do, and what to do when something goes wrong.

A script builds the PDFs from text files in the repository, and every later milestone updates them. The repository is public, so all pictures come from the practice lab. They never show a real system.

## Safety, testing and risks

### Two safety rules change from the PathProof plan

PathProof only looked: it never logged in, attacked or changed anything. You now want a real breacher and protector, so two milestones go further, with limits:

- **App M6 and App M7 send active tests.** They are off by default, need `level = "active"` in the scope file and proof that you own the target, use only your own test users, and stop at proof. They never delete data, guess passwords or flood a server.
- **AWS M5 can change AWS.** Only one change at a time, only after you type yes, with a separate role and an undo.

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
- Ferrobreach scans its own code from App M4, and attacks its own API and website in Part 2.
- For every API address, one test signs in as another account and must be refused.
- The terminal viewer removes hidden control characters from scanned text, so a hostile site can’t play tricks on your terminal.
- The HTML page shows scanned text only as text. It never runs it, and it loads nothing from the internet.
- Each milestone with new checks is compared with a known tool on the same lab: ZAP, osv-scanner, Brakeman, Semgrep or Prowler. We write down what we missed.
- Each milestone ends with a short security review of our own new code and an updated threat model.
- Scanned sites and files are treated as hostile. Tests feed the tool broken, huge and tricky answers.

### Main risks

| Risk | What we do |
| --- | --- |
| You wait for Ferrobreach and your systems stay open | The “Protect yourself now” steps don’t need it |
| A clean report gives false confidence | Every report lists what was not checked, and we compare with known tools |
| A scan disturbs your live app | Look-only first, a speed limit, and active tests on a copy |
| Someone steals your scan results | A private file, no secrets inside, and disk encryption on your Mac |
| The plan is large for one person | v0.1, v1.0 and v2.0 are each useful alone. Part 1 covers your app and your cloud, so you can stop there and still reach your goal |
| The online database is stolen | No AWS keys or secrets in it, separate accounts, security tests before Web M6, and deleting on request |
| Nobody pays for the dashboard | The free tool is useful alone, and real payments come last, after people use it |
| False alarms make people ignore the tool | Safe examples in every test, and a clear difference between proven and possible |
| The pretend AWS behaves differently from the real one | From AWS M1 we also use an empty AWS account that belongs to you |
| A forgotten test server costs money | The AWS M6 comparison prints a cost estimate first and deletes everything after |
| Someone attacks Ferrobreach itself, as happened to the [Trivy scanner](https://github.com/aquasecurity/trivy/security/advisories/GHSA-69fq-xp46-6x23) in March 2026 | Fixed library versions, few libraries, GitHub Actions fixed to an exact commit, and signed downloads |
| Prowler adds a feature we planned | We compare again at AWS M6 and Web M4 and update the table |
| Someone misuses the tool | The scope gate, proof of ownership, the activity log and a clear notice in the README |
| Your AWS account waits, because the app comes first | The “Protect yourself now” list covers AWS, with a Prowler scan every month until AWS M1 |
| The test browser opens something outside your permission | It uses an empty profile, blocks every address that is not in the scope file, and never uses your own logins |

### Sources

Checked on 31 December 2026 and 1 January 2027: [Prowler README](https://github.com/prowler-cloud/prowler) and its documentation files linked above, [Prowler pricing](https://prowler.com/pricing), [AWS penetration testing policy](https://aws.amazon.com/security/penetration-testing/), [OWASP Top 10:2025](https://top10.owasp.org/2025/0x00_2025-Introduction/) and [crates.io](https://crates.io) for library versions.
