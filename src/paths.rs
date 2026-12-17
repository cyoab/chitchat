//! Where chitchat keeps its data.
//!
//! Everything lives under one directory, `~/.chitchat` by default, so that every
//! agent on the machine shares the same database. `CHITCHAT_HOME` overrides it,
//! which tests and throwaway experiments rely on.

use std::path::PathBuf;

#[cfg(not(test))]
use anyhow::Context;
use anyhow::Result;

pub const HOME_ENV: &str = "CHITCHAT_HOME";

// Unit tests sometimes reach this indirectly through hooks or config backups.
// The CLI integration tests set their own homes on each child process.
#[cfg(test)]
pub fn home() -> Result<PathBuf> {
    thread_local! {
        static HOME: tempfile::TempDir = tempfile::tempdir().unwrap();
    }
    Ok(HOME.with(|dir| dir.path().to_owned()))
}

#[cfg(not(test))]
pub fn home() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os(HOME_ENV).filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    let home =
        dirs::home_dir().context("could not determine the home directory; set CHITCHAT_HOME")?;
    Ok(home.join(".chitchat"))
}

pub fn db_path() -> Result<PathBuf> {
    Ok(home()?.join("chitchat.db"))
}
