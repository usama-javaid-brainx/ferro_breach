# Practice lab

Weak apps for safe practice. They listen only on your own computer.

You need Docker. Start and stop the lab from the main folder:

```sh
docker compose -f lab/compose.yaml up -d --wait
docker compose -f lab/compose.yaml down
```

| App | Address | Used from |
| --- | --- | --- |
| Weak app | http://127.0.0.1:8081 | M2 |
| Safe app, the same site repaired | http://127.0.0.1:8082 | M2 |
| Open Redis database | 127.0.0.1:16379 | M2 |
| Pretend AWS (moto) | http://127.0.0.1:5001 | M4 |
| OWASP Juice Shop | http://127.0.0.1:3001 | M8 |

## Mistakes planted in the weak app

- `/.env` is public. Its passwords are invented.
- `/backup/` lists its files.
- The login cookie has no Secure, HttpOnly or SameSite.
- The security headers are missing.
- The server shows its exact version.

Never put this lab on the internet, and never put real data in it.
