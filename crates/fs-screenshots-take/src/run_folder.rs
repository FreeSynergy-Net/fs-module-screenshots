//! The private folder of one run: runtime, config, data and cache folders, removed at the end.
//!
//! Pattern: Guard (removes its folder when dropped).

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::TakeError;

/// Where the run folders live by default; never `/tmp`.
pub const DEFAULT_BASE: &str = "/srv/FreeSynergy/.scratch/shot-run";

/// The folder `<base>/<pid>` with the four XDG folders of the program inside.
#[derive(Debug)]
pub struct RunFolder {
    root: PathBuf,
}

impl RunFolder {
    /// Creates the folder; the runtime folder gets mode 0700.
    ///
    /// # Errors
    /// `Io` when a folder cannot be made.
    pub fn create(base: &Path) -> Result<Self, TakeError> {
        let root = base.join(std::process::id().to_string());
        for name in ["runtime", "config", "data", "cache"] {
            let folder = root.join(name);
            fs::create_dir_all(&folder)
                .map_err(|e| TakeError::io(format!("creating {}", folder.display()), e))?;
        }
        protect(&root.join("runtime"))?;
        Ok(Self { root })
    }

    /// The root of the run folder.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The environment of every process of the run: its own XDG folders, and no Wayland.
    #[must_use]
    pub fn environment(&self) -> [(&'static str, PathBuf); 4] {
        [
            ("XDG_RUNTIME_DIR", self.root.join("runtime")),
            ("XDG_CONFIG_HOME", self.root.join("config")),
            ("XDG_DATA_HOME", self.root.join("data")),
            ("XDG_CACHE_HOME", self.root.join("cache")),
        ]
    }
}

/// Mode 0700 on the runtime folder.
#[cfg(unix)]
fn protect(runtime: &Path) -> Result<(), TakeError> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(runtime, fs::Permissions::from_mode(0o700))
        .map_err(|e| TakeError::io(format!("protecting {}", runtime.display()), e))
}

/// A system without modes keeps the folder as made.
#[cfg(not(unix))]
#[allow(clippy::unnecessary_wraps)]
fn protect(_runtime: &Path) -> Result<(), TakeError> {
    Ok(())
}

impl Drop for RunFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
