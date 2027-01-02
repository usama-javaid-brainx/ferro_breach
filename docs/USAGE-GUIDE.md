# Usage guide

This guide grows with every milestone. Now you can set your permission, ask the
gate, and look at a website from outside.

From the project folder, write `cargo run --` where the pictures say
`ferrobreach`.

## 1. Allow the practice lab

```sh
cargo run -- init --lab
```

![init creates scope.toml](images/m1-init.png)

This allows only your own computer and the pretend AWS account, for 90 days.

For your own app, run `cargo run -- init` and answer the questions. The file
starts at level `look`. An existing file is never replaced.

## 2. Ask if you may test something

```sh
cargo run -- check my-lab
```

![my-lab is allowed](images/m1-allowed.png)

You can also ask for one host or one AWS account number.

## 3. See the gate say no

![example.com and a higher level are refused](images/m1-refused.png)

The first is not in the file. The second is in the file, but only at level
`look`.

## 4. See what the tool did

```sh
cargo run -- log
```

![the activity log](images/m1-log.png)

## 5. Start the practice lab

You need Docker.

```sh
docker compose -f lab/compose.yaml up -d --wait
```

Did you make `scope.toml` in App M1? Then add this line to the target `my-lab`,
or delete the file and run `init --lab` again. Without it, the scan also looks
at other programs on your computer.

```toml
ports = [8081, 8082, 8444, 16379]
```

## 6. See what can be checked

```sh
cargo run -- checks
```

![the list of checks](images/m2-checks.png)

## 7. Scan the weak site

```sh
cargo run -- scan my-lab --ports 8081,16379
```

![13 problems on the weak site](images/m2-scan.png)

How to read it:

- The worst problems come first. Start at the top.
- **proven** means the tool saw it. **possible** means a person must look.
- **Fix** is the shortest way to repair it. Longer fixes come in App M3.
- **NOT CHECKED** is as important as the problems. Nobody looked there.

## 8. Scan the repaired site

![no problems on the repaired site](images/m2-safe.png)

The same site without the mistakes. A good tool stays quiet here.

## 9. Choose what to run

```sh
cargo run -- scan my-lab --only https --severity high
```

![only the HTTPS checks](images/m2-choose.png)

Use `--only`, `--skip`, `--severity` and `--ports`, alone or together.

## 10. Scan your own site

Do this only for a site that you own, or with written permission from its owner.

1. Run `cargo run -- init` and give the exact names, such as `shop.example` and
   `www.shop.example`.
2. Is the site at a hosting company or behind a firewall service? Read their
   rules for security tests first.
3. Run `cargo run -- scan YOUR-TARGET`. A site takes about one minute.
4. Keep the result private. It shows an attacker where to begin.

The tool sends only normal GET requests, at most five a second. Your server log
shows them with the name `Ferrobreach`.

## 11. See every request

![the log shows each request](images/m2-log.png)

## When something goes wrong

| Message | What to do |
| --- | --- |
| `I can't read scope.toml` | Run `init` first, or go to the folder that has the file |
| `permission ended on ...` | Ask the owner for permission again, then change `expires` |
| `is not in your scope file` | Add it only if you have permission |
| `mistake in the scope file` | The message shows the line. Compare it with `scope.example.toml` |
| `this target has no hosts` | The target has only AWS accounts. Those checks come in AWS M1 |
| `your scope file does not allow these ports` | Change `ports` in `scope.toml`, or leave out `--ports` |
| `points to the private address` | Right for a test server? Then add that address to `hosts` too |
| `the server asked us to slow down` | Wait some minutes, then scan again with fewer checks |
| `port is already allocated` when the lab starts | Another program uses that port. Stop it, or change the first port number in `lab/compose.yaml` |
