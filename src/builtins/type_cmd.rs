use std::io::Write;
use std::path::Path;

use super::Builtin;
use crate::errors::ShellError;
use crate::exec;

pub(super) fn run(args: &[String], cwd: &Path, out: &mut impl Write) -> Result<u8, ShellError> {
    let [cmd] = args else {
        return exec::run_external("type", args, &[], cwd);
    };

    if Builtin::from_name(cmd).is_some() {
        writeln!(out, "{cmd} is a shell builtin")?;
        Ok(0)
    } else if let Some(path) = exec::find_executable(cmd) {
        writeln!(out, "{cmd} is {}", path.display())?;
        Ok(0)
    } else {
        writeln!(out, "{cmd}: not found")?;
        Ok(1)
    }
}
