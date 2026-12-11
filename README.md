# Rust Shell

This project started from the [CodeCrafters "Build Your Own Shell"](https://app.codecrafters.io/courses/shell/overview)
challenge and was then developed independently as a playground for practicing Rust architecture: layered modules, typed
error handling, process I/O, and automated testing.

## Features

- **REPL & exit codes:** interactive prompt, clean `EOF` / `exit` handling, and Unix exit statuses.
- **Parser:** state-machine tokenizer handling single quotes, double quotes, backslash escaping, redirections, and
  pipelines.
- **Built-in commands:**
    - `echo` — prints arguments
    - `type` — identifies shell builtins and resolves executables in `PATH`
    - `pwd` — prints the shell's current working directory
    - `cd` — supports absolute paths, relative paths, `..`, `~`, and `~/...`
    - `exit` — exits cleanly with the last command's status code
- **External commands:** resolves executables from `PATH` and runs them with the shell's working directory.
- **Redirections:** `>`, `1>`, `>>`, `1>>`, `2>`, and `2>>` for both built-ins and external commands.
- **Pipelines:** multi-stage pipelines (`cmd1 | cmd2 | cmd3`) using `Stdio::piped()`, concurrent `.spawn()`.
- **Typed errors:** `ParseError` and `ShellError` printed to `stderr` while keeping the REPL alive.
- **Testing:** unit tests for parsing and error codes plus end-to-end CLI integration tests.

## Project Structure

```text
src/
├── main.rs            # Thin REPL entrypoint
├── lib.rs             # Library root
├── parser.rs          # Tokenizer and parser
├── shell.rs           # Shell state 
├── builtins.rs        # Builtin enum and dispatcher
├── builtins/
│   ├── cd.rs          # cd implementation 
│   └── type_cmd.rs    # type implementation
├── exec.rs            # PATH lookup, redirections, external commands & pipelines
└── errors.rs          # ShellError and Unix exit-code mapping

tests/
└── cli.rs             # End-to-end CLI integration tests
```

## Running

```sh
cargo run
```

Example session:

```sh
$ pwd
/home/user/project
$ cd /tmp
$ echo "hello world" > out.txt
$ cat out.txt | wc -w
1
$ type cd
cd is a shell builtin
$ exit
```

## Checks & Tests

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
