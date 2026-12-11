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

#[test]
fn redirect_stdout_truncate_and_append() {
    let dir = tempfile::tempdir().unwrap();
    let out_file = dir.path().join("out.txt");
    let script = format!(
        "echo first > {}\necho second >> {}\n",
        out_file.display(),
        out_file.display()
    );

    shell()
        .write_stdin(script)
        .assert()
        .success()
        .stdout(predicate::str::contains("first").not())
        .stdout(predicate::str::contains("second").not())
        .stderr(predicate::str::is_empty());

    assert_eq!(
        std::fs::read_to_string(&out_file).unwrap(),
        "first\nsecond\n"
    );
}

#[test]
fn redirect_stderr_from_external_command() {
    let dir = tempfile::tempdir().unwrap();
    let err_file = dir.path().join("err.txt");
    let script = format!(
        "ls /definitely-does-not-exist-xyz 2> {}\n",
        err_file.display()
    );

    shell()
        .write_stdin(script)
        .assert()
        .stderr(predicate::str::is_empty());

    let content = std::fs::read_to_string(&err_file).unwrap();
    assert!(!content.is_empty());
}

#[test]
fn pipeline_connects_three_commands() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("words.txt");
    std::fs::write(&input, "rust\njava\nrustacean\n").unwrap();

    let script = format!("cat {} | grep rust | wc -l\n", input.display());
    shell()
        .write_stdin(script)
        .assert()
        .success()
        .stdout(predicate::str::contains("2"))
        .stderr(predicate::str::is_empty());
}

#[test]
fn pipeline_works_with_trailing_redirect() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("words.txt");
    let output = dir.path().join("filtered.txt");
    std::fs::write(&input, "rust\njava\nrustacean\n").unwrap();

    let script = format!(
        "cat {} | grep rust > {}\n",
        input.display(),
        output.display()
    );
    shell()
        .write_stdin(script)
        .assert()
        .success()
        .stderr(predicate::str::is_empty());

    assert_eq!(
        std::fs::read_to_string(&output).unwrap(),
        "rust\nrustacean\n"
    );
}
