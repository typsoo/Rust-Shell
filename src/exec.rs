use std::env;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command as ProcessCommand, Stdio};

use crate::errors::ShellError;
use crate::parser::{Command, RedirectMode, Redirection, Stream};

pub(crate) fn run_external(
    program: &str,
    args: &[String],
    redirects: &[Redirection],
    cwd: &Path,
) -> Result<u8, ShellError> {
    let Some(path) = find_executable(program) else {
        return Err(ShellError::CommandNotFound(program.to_string()));
    };

    let mut cmd = ProcessCommand::new(&path);
    cmd.arg0(program).args(args).current_dir(cwd);
    apply_redirects(&mut cmd, redirects, cwd)?;

    let status = cmd.status()?;

    let code = status
        .code()
        .and_then(|c| u8::try_from(c).ok())
        .unwrap_or(1);

    Ok(code)
}

pub(crate) fn run_pipeline(commands: &[Command], cwd: &Path) -> Result<u8, ShellError> {
    let paths: Vec<PathBuf> = commands
        .iter()
        .map(|cmd| {
            find_executable(&cmd.program)
                .ok_or_else(|| ShellError::CommandNotFound(cmd.program.clone()))
        })
        .collect::<Result<_, _>>()?;

    let mut prev_stdout: Option<ChildStdout> = None;
    let mut children: Vec<Child> = Vec::with_capacity(commands.len());

    for (i, (command, path)) in commands.iter().zip(paths.iter()).enumerate() {
        let is_last = i + 1 == commands.len();

        let mut cmd = ProcessCommand::new(path);
        cmd.arg0(&command.program)
            .args(&command.args)
            .current_dir(cwd);

        if let Some(prev) = prev_stdout.take() {
            cmd.stdin(Stdio::from(prev));
        }

        if !is_last {
            cmd.stdout(Stdio::piped());
        }

        apply_redirects(&mut cmd, &command.redirects, cwd)?;

        let mut child = cmd.spawn()?;
        prev_stdout = child.stdout.take();
        children.push(child);
    }

    let mut last_code = 0;
    for mut child in children {
        let status = child.wait()?;
        last_code = status
            .code()
            .and_then(|c| u8::try_from(c).ok())
            .unwrap_or(1);
    }

    Ok(last_code)
}

fn apply_redirects(
    cmd: &mut ProcessCommand,
    redirects: &[Redirection],
    cwd: &Path,
) -> io::Result<()> {
    for redir in redirects {
        let file = open_redirect(redir, cwd)?;
        match redir.stream {
            Stream::Stdout => {
                cmd.stdout(Stdio::from(file));
            }
            Stream::Stderr => {
                cmd.stderr(Stdio::from(file));
            }
        }
    }
    Ok(())
}

pub(crate) fn open_redirect(redir: &Redirection, cwd: &Path) -> io::Result<File> {
    let target = Path::new(&redir.target);
    let path = if target.is_absolute() {
        target.to_path_buf()
    } else {
        cwd.join(target)
    };

    let mut opts = OpenOptions::new();
    opts.write(true).create(true);
    match redir.mode {
        RedirectMode::Truncate => {
            opts.truncate(true);
        }
        RedirectMode::Append => {
            opts.append(true);
        }
    }

    opts.open(path)
}

pub(crate) fn find_executable(command: &str) -> Option<PathBuf> {
    let path_var = env::var("PATH").unwrap_or_default();

    env::split_paths(&path_var)
        .map(|dir| dir.join(command))
        .find(|candidate| {
            fs::metadata(candidate)
                .is_ok_and(|meta| meta.is_file() && (meta.permissions().mode() & 0o111 != 0))
        })
}
