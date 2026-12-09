use std::env;
use std::fs;
use std::path::PathBuf;

use crate::errors::ShellError;

pub(super) fn run(args: &[String], cwd: &mut PathBuf) -> Result<u8, ShellError> {
    let raw = args.first().map(String::as_str).unwrap_or("~");

    let target = if raw == "~" {
        env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or_else(|| ShellError::NoSuchDirectory(raw.to_string()))?
    } else if let Some(rest) = raw.strip_prefix("~/") {
        env::var_os("HOME")
            .map(|home| PathBuf::from(home).join(rest))
            .ok_or_else(|| ShellError::NoSuchDirectory(raw.to_string()))?
    } else {
        PathBuf::from(raw)
    };

    let candidate = if target.is_absolute() {
        target
    } else {
        cwd.join(target)
    };

    let resolved = fs::canonicalize(&candidate)
        .map_err(|_| ShellError::NoSuchDirectory(raw.to_string()))?;

    if !resolved.is_dir() {
        return Err(ShellError::NotADirectory(raw.to_string()));
    }

    *cwd = resolved;
    Ok(0)
}
