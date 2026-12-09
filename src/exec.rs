use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command as ProcessCommand;

use crate::errors::ShellError;

pub(crate) fn run_external(program: &str, args: &[String], cwd: &Path) -> Result<u8, ShellError> {
    let Some(path) = find_executable(program) else {
        return Err(ShellError::CommandNotFound(program.to_string()));
    };

    let status = ProcessCommand::new(&path)
        .arg0(program)
        .args(args)
        .current_dir(cwd)
        .status()?;

    let code = status
        .code()
        .and_then(|c| u8::try_from(c).ok())
        .unwrap_or(1);

    Ok(code)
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
