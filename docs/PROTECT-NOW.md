# Protect your app and cloud now

Ferrobreach is not ready to protect you yet. These steps work today, with tools
that already exist. Start at the top, because the first steps stop the most
common attacks.

**Before you start**

- Do this only on an app and an AWS account that you own. If they belong to your
  company or a client, get written permission first.
- Change one thing at a time. Check that your app still works, then go on.
- Never put a password or key in a chat, a ticket or a file in Git.

Last checked: 1 January 2027. The commands come from each tool's own
documentation. We have not run them on your systems.

## First: your accounts

- [ ] **1. Turn on two-step login (MFA)** for AWS root, every AWS user, GitHub,
      your email and the company where you bought your domain. Use a passkey or
      a security key where you can. Your email matters most, because it can
      reset all the other passwords.
- [ ] **2. Put away the AWS root user.** Delete its access keys in the AWS
      console under "Security credentials". Use root only for the few tasks
      that need it.
- [ ] **3. Stop using long-life AWS keys.** People sign in through IAM Identity
      Center. Servers and functions use an IAM role. Delete keys that nobody
      uses. [AWS explains it here](https://docs.aws.amazon.com/IAM/latest/UserGuide/best-practices.html).
      *Careful:* find out what uses a key before you delete it. Make it inactive
      first and wait a few days.

## Next: your code

- [ ] **4. Look for leaked secrets.** Run this in your app's folder:

      ```sh
      brew install gitleaks
      gitleaks git -v --redact
      ```

      It also looks in the Git history. If it finds a real key, make a new key,
      change your app to use it, and then cancel the old one. Deleting it from
      the code is not enough, because someone may already have a copy.
- [ ] **5. Update what is old.** In GitHub, open your repository's security
      settings and turn on Dependabot alerts and secret scanning. To check on
      your own computer, install
      [osv-scanner](https://github.com/google/osv-scanner/releases) and run:

      ```sh
      osv-scanner scan source -r .
      ```

      Turn on automatic security updates for your servers too.

## Then: your AWS account

- [ ] **6. Close open doors.** In each security group, look for `0.0.0.0/0` and
      `::/0`. Only your website's ports (80 and 443) should be open to everyone.
      Databases, SSH and admin pages should not.
      *Careful:* check first how you connect yourself, or you may lock yourself
      out. AWS Session Manager can replace SSH.
- [ ] **7. Block public access to S3** for the whole account.
      *Careful:* if a bucket serves your website directly, this breaks the site.
      Put CloudFront in front of it first.
- [ ] **8. Require IMDSv2 on EC2.** IMDS is where a server gets its AWS keys.
      Version 2 makes them harder to steal. The
      [account setting](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/configuring-IMDS-new-instances.html)
      works per region and only for new servers, so change old servers one by
      one. *Careful:* check that your app supports version 2.
- [ ] **9. Turn on alarms.**
      - **GuardDuty** looks for signs of an attack. Turn it on in every region
        you can. It is
        [free for 30 days](https://aws.amazon.com/guardduty/pricing/), then you
        pay for what it reads.
      - **CloudTrail** records who did what. AWS keeps
        [90 days](https://docs.aws.amazon.com/awscloudtrail/latest/userguide/view-cloudtrail-events.html)
        without any setup. Create a trail to keep more.
      - **A billing alarm** (AWS Budgets) warns you when costs jump. That is
        often the first sign that someone is using your account.
- [ ] **10. Make backups, and restore one.** Keep a copy that your daily AWS
      user can't delete, for example in a second AWS account. A backup that you
      never restored is only a hope.

## Now get a first list of problems

- [ ] **11. Scan AWS with Prowler.** It only reads. Give it a role with the AWS
      policies `SecurityAudit` and `ViewOnlyAccess`, not your admin user.

      ```sh
      brew install prowler
      prowler aws
      prowler dashboard
      ```

      The list will be long. Begin with "critical" and "high", and ignore the
      rest for now.
- [ ] **12. Look at your website with ZAP.** The baseline scan
      [does not attack](https://www.zaproxy.org/docs/docker/baseline-scan/).
      Replace the address with your own:

      ```sh
      docker run -v "$(pwd)":/zap/wrk/:rw -t ghcr.io/zaproxy/zaproxy:stable \
        zap-baseline.py -t https://www.example.com -r zap-report.html
      ```

      Do not run `zap-full-scan.py` on your live site. That one does attack.

Keep both reports private. They are a list of ways into your system.

## Every month

Ferrobreach checks applications first. It checks AWS only from milestone AWS M1,
so this list protects your AWS account until then.

- [ ] Run step 11 (Prowler) again and look for anything new.
- [ ] Look at the GuardDuty findings and your AWS bill.
- [ ] Update packages and servers again (step 5).
- [ ] Delete users, keys and servers that nobody uses any more.

## If you think you are being attacked

1. **Stay calm and write down** what you see, with the time.
2. **Don't delete anything** that looks strange. You need it to understand what
   happened. Cut the server's network access instead of removing it.
3. **Cancel stolen access.** Make the leaked keys inactive, change the
   passwords of root and your email, and sign out all sessions.
4. **Look for what the attacker left:** new users, new keys, new roles and
   servers in regions you never use.
5. **Ask for help.** Follow
   [the AWS guide for a hacked account](https://repost.aws/knowledge-center/potential-account-compromise)
   and open an AWS support case. For a serious case, hire a specialist.
6. **Customer data may be involved?** Ask a lawyer quickly. Many countries have
   a short limit for telling people.

Write the phone numbers and names you would need on paper today. During an
attack you may not be able to open your email.

## What these steps can't do

They close the most common doors. They don't find every mistake in your own
app, and nothing can promise that you are safe. If your app holds customer data,
pay an independent person to test it before you grow.
