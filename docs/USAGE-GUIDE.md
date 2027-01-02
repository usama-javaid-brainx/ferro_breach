# Usage guide

This guide grows with every milestone. Now you can set your permission, look at a
website from outside, and repair what you find.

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

![14 problems on the weak site](images/m2-scan.png)

How to read it:

- The worst problems come first. Start at the top.
- **proven** means the tool saw it. **possible** means a person must look.
- **FB-001** is the number of a problem. It keeps this number for ever.
- **Fix** is the short version. `ferrobreach fix` shows all steps.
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

## 12. Read the results in your browser

```sh
cargo run -- report --open
```

![the results page](images/m3-report.png)

Start at "Fix this first". Click a problem to open it, and choose your
technology, such as Nginx or Rails. The page works offline, on a phone and in
dark mode. To get a PDF, print it and choose "Save as PDF".

It is saved in `.ferrobreach/reports`. Use `--output FILE` for another place.

## 13. Or stay in the terminal

```sh
cargo run -- view
```

![the visual screen](images/m3-view.png)

| Key | What it does |
| --- | --- |
| Up, Down | Choose a problem |
| Enter | Open the whole fix, and go back |
| f | Show only one severity |
| / | Search |
| r | Show the repaired problems |
| q | Leave |

## 14. Repair a problem and prove it

Try it on the lab. Your number may be different.

1. `cargo run -- fix FB-004 --for nginx` shows the exact fix.

   ![the fix card](images/m3-fix.png)

2. Open `lab/weak-app/nginx.conf`. Put the line `add_header ...` below
   `root /site;`.
3. Run `docker compose -f lab/compose.yaml restart weak-app`.
4. `cargo run -- verify FB-004` looks at exactly this place again.

   ![before and after](images/m3-verify.png)

`verify` has three answers: fixed, still open, and not checked. "Not checked"
changes nothing, because silence is no proof.

Put the lab back with `git checkout lab/weak-app/nginx.conf` and the same
restart.

## 15. Show what you repaired

```sh
cargo run -- report --repaired --open
```

![the repair report](images/m3-repaired.png)

## 16. Use the results in other programs

```sh
cargo run -- report --format csv      # a spreadsheet
cargo run -- report --format json     # your own programs
cargo run -- report --format sarif    # GitHub and code editors
```

## 17. Delete old results

```sh
cargo run -- delete my-lab
```

Reports that you made are separate files. Delete them yourself.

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
| `there are no results yet` | Run a scan first. Results belong to the folder where you ran it |
| `is no longer in your scope file` | `verify` needs the same permission as the scan. Add the host or port again |
| `I can't open a browser here` | Open the file yourself. The line above shows where it is |
| `port is already allocated` when the lab starts | Another program uses that port. Stop it, or change the first port number in `lab/compose.yaml` |
