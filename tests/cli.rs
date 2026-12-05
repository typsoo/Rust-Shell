use assert_cmd::Command;
use predicates::prelude::*;

fn shell() -> Command {
    Command::new(env!("CARGO_BIN_EXE_codecrafters-shell"))
}

#[test]
fn echo_prints_to_stdout_and_exits_zero() {
    shell()
        .write_stdin("echo hello world\n")
        .assert()
        .success()
        .stdout(predicate::str::contains("hello world"))
        .stderr(predicate::str::is_empty());
}

#[test]
fn unterminated_quote_writes_stderr_and_exits_2() {
    shell()
        .write_stdin("echo \"oops\n")
        .assert()
        .code(2)
        .stdout(predicate::str::contains("oops").not())
        .stderr(predicate::str::contains("unterminated quote"));
}

#[test]
fn unknown_command_writes_stderr_and_exits_127() {
    shell()
        .write_stdin("nosuchcommand\n")
        .assert()
        .code(127)
        .stdout(predicate::str::contains("command not found").not())
        .stderr(predicate::str::contains("nosuchcommand: command not found"));
}

#[test]
fn repl_recovers_after_error_and_updates_exit_code() {
    shell()
        .write_stdin("nosuchcommand\necho still alive\n")
        .assert()
        .success()
        .stdout(predicate::str::contains("still alive"))
        .stderr(predicate::str::contains("command not found"));
}
