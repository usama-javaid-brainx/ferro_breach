# Ferrobreach and ZAP on the practice lab

[ZAP](https://www.zaproxy.org) is a well-known free scanner for web apps. We ran
it on our lab on 2 January 2027 to learn what we miss.

ZAP 2.17.1 ran twice on the weak site: `zap-baseline.py`, which only looks, and
`zap-full-scan.py`, which also attacks. On the weak HTTPS site only the baseline
ran. Ferrobreach only looks.

| Planted mistake | Ferrobreach | ZAP baseline | ZAP full scan |
| --- | --- | --- | --- |
| Public `/.env` | Found | No | Found |
| Public `/.git/HEAD` | Found | No | No |
| Folder list at `/backup/` | Found | No | No |
| Key in `app.js` | Found | No | No |
| Public source map | Found | No | No |
| CORS with cookies | Found | No | No |
| Cookie without HttpOnly or SameSite | Found | Found | Found |
| Cookie without Secure | Found | No | No |
| Missing CSP, framing and nosniff headers | Found | Found | Found |
| Exact server version | Found | Found | Found |
| Expired certificate | Found | No | Not run |
| TLS 1.0 and 1.1 | Found | No | Not run |
| Redis without a password | Found | Not its job | Not its job |

## What ZAP reports and we don't

- **Cache rules** (weak HTTPS site). ZAP asks a person to look at them again. We
  have no such check. It matters for pages behind a login, so it belongs to
  App M6.
- **HSTS for an IP address.** ZAP reports that it is missing. Browsers ignore
  HSTS for an IP address, so we say "does not apply". For real names we check it.
- **Version on error pages.** ZAP also finds the version in the text of the 404
  page. We report the same version from the header.

## Please read this fairly

We planted these mistakes ourselves, so the lab suits our checks. ZAP is a much
bigger tool: it logs in, attacks forms, and has many checks for things that are
not in our lab, such as mixed content and old libraries. We have none of that
yet. App M3 to App M7 bring a large part of it, and each one is compared again.
