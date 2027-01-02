# Container images

**What it does.** It looks inside a Docker image on your computer: weak system
packages, weak app packages, forgotten keys, and if it runs as root.

**Everyday example.** You packed a suitcase long ago. Before you travel, you open
it: what is out of date, and what should never travel with you?

**How it works inside.** `crates/code/src/image.rs` asks Docker to save the image
into one temporary file and reads that file. The image is never started and
nothing from it is written to your disk. An image is a pile of layers. A key that
a later layer deletes is still inside, so all layers are read.

**How to use it.** Write it in `scope.toml`, then scan:

```toml
images = ["my-shop:latest"]
```

`ferrobreach scan NAME --only image`

**What it can't do.** It knows Debian, Ubuntu and Alpine. Every other system is
"not checked". Programs that somebody copied in by hand have no name in any list,
so they are not found. Weaknesses of the Linux kernel are left out, because a
container uses the kernel of the computer that it runs on. The Ubuntu list is a
download of about 1 GB.
