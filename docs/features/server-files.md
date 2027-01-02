# Docker, server and workflow files

**What it does.** It reads your settings files and finds the dangerous lines.

| Files | What it finds |
| --- | --- |
| Dockerfile, Compose | The app runs as root, too much power, passwords, an open database, the whole folder copied, downloads that nobody compares, no fixed version |
| Nginx, Apache | A path that leads outside its folder, headers that get lost, open folder lists and status pages, old TLS |
| GitHub workflows | Code from strangers with your secrets, text from strangers in a command, too many rights, actions without a fixed version |

**Everyday example.** An inspector who reads the building plan. Some mistakes are
easier to see there than from the street.

**How it works inside.** `docker.rs`, `server.rs` and `workflows.rs` in
`crates/code/src` read the files. Nothing in them is started.

**How to use it.** `ferrobreach scan NAME --only docker,server,workflows`

**What it can't do.** It reads each file alone. It does not follow `include` in
Nginx, and does not know settings that you change on the server by hand. It does
not read Kubernetes or Terraform files yet.
