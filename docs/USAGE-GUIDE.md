# Usage guide

This guide grows with every milestone. In App M1 you can set your permission and
ask the gate.

The pictures show the tool after exercise 1 of the [App M1 lesson](learn/m1.md).
Before that, `check` always says that the permission has ended.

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

## When something goes wrong

| Message | What to do |
| --- | --- |
| `I can't read scope.toml` | Run `init` first, or go to the folder that has the file |
| `permission ended on ...` | Do exercise 1. After that: ask the owner again, then change `expires` |
| `is not in your scope file` | Add it only if you have permission |
| `mistake in the scope file` | The message shows the line. Compare it with `scope.example.toml` |
| `port is already allocated` when the lab starts | Another program uses that port. Stop it, or change the first port number in `lab/compose.yaml` |
