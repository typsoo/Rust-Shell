use std::env;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command as ProcessCommand, Stdio};

use crate::errors::ShellError;
use crate::parser::{RedirectMode, Redirection, Stream};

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

    let status = cmd.status()?;

    let code = status
        .code()
        .and_then(|c| u8::try_from(c).ok())
        .unwrap_or(1);

    Ok(code)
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
