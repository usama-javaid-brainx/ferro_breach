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

Never put this lab on the internet, and never put real data in it.
