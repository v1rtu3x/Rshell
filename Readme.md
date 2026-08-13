# Rust Shell

A small command-line shell written in Rust.

## Features

* Interactive shell prompt
* Built-in `exit` command
* Built-in `echo` command
* Built-in `type` command
* Built-in `pwd` command
* Built-in `cd` command
* Finds external programs available in `PATH`
* Runs external programs with arguments

## Project Structure

```text
rust-shell/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── .gitignore
└── src/
    ├── main.rs
    ├── shell.rs
    └── commands.rs
```

## Running the Shell

Make sure Rust and Cargo are installed.

Clone the repository and enter the project directory:

```bash
git clone <your-repository-url>
cd rust-shell
```

Build the project:

```bash
cargo build
```

Run the shell:

```bash
cargo run
```

You should see:

```text
$
```

You can then enter commands such as:

```text
$ echo hello
hello
```

```text
$ type echo
echo is a shell builtin
```

```text
$ type ls
ls is /usr/bin/ls
```

External commands can also be executed:

```text
$ ls -la
```

```text
$ pwd
```

```text
$ git --version
```

To leave the shell:

```text
$ exit
```

## Built-in Commands

### `exit`

Terminates the shell.

```text
$ exit
```

### `echo`

Prints the provided text.

```text
$ echo Hello world
Hello world
```

### `type`

Shows whether a command is a shell builtin or an external executable.

```text
$ type echo
echo is a shell builtin
```

```text
$ type ls
ls is /usr/bin/ls
```

## Dependencies

The project uses the `which` crate to locate external programs.

```toml
[dependencies]
which = "8"
```

## Build

Create a debug build:

```bash
cargo build
```

Create an optimized release build:

```bash
cargo build --release
```

The release executable will be located at:

```text
target/release/rshell
```
