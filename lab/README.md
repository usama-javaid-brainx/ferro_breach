# Practice lab

Weak apps for safe practice. They listen only on your own computer.

You need Docker. Start and stop the lab from the main folder:

```sh
docker compose -f lab/compose.yaml up -d --wait
docker compose -f lab/compose.yaml down
```

| App | Address | Used from |
| --- | --- | --- |
| Weak app | http://127.0.0.1:8081 | App M2 |
| Safe app, the same site repaired | http://127.0.0.1:8082 | App M2 |
| Weak HTTPS | https://127.0.0.1:8444 | App M2 |
| Open Redis database | 127.0.0.1:16379 | App M2 |
| Pretend AWS (moto) | http://127.0.0.1:5001 | AWS M1 |
| OWASP Juice Shop | http://127.0.0.1:3001 | App M7 |

## Mistakes planted in the weak app

- `/.env` is public. Its passwords are invented.
- `/backup/` lists its files.
- The login cookie has no Secure, HttpOnly or SameSite.
- The security headers are missing.
- The server shows its exact version.
- `/app.js` holds a private key (invented), and its source map is public.
- `/.git/HEAD` is public, a sign that the whole source code may be.
- `/account` lets every website read it with the login of the visitor (CORS).

The weak HTTPS app has an expired certificate that no authority signed, and it
still accepts TLS 1.0 and 1.1. Its key is in this folder on purpose. Never trust
or reuse it.

## Practice code

`weak-code` is a small project with planted mistakes, and `safe-code` is the same
project repaired. They are only read. Never install or start them: one package in
`weak-code` was really made to steal money, and only its name is in our file.

| File | Planted mistakes |
| --- | --- |
| `package-lock.json` | A harmful package, one that attackers use, and two weak ones |
| `config/payment.js` | A private key (invented) |
| `Dockerfile`, `compose.yaml` | Root, a password, an open database, too much power, no fixed version |
| `nginx/`, `apache/` | A path that leads outside, lost headers, open lists, old TLS |
| `.github/workflows/test.yml` | Code and text from strangers, too many rights |

Never put this lab on the internet, and never put real data in it.
