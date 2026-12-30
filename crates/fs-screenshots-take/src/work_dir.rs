//! The work folder of the runs: given, or below the caller's own runtime or cache folder; never a fixed path.
//!
//! Pattern: Pure function (the environment is a closure, so a row can fake it).

use std::path::PathBuf;

use crate::error::TakeError;

/// `<XDG_RUNTIME_DIR>/fs-shot`, else `<XDG_CACHE_HOME>/fs-shot`, else `<HOME>/.cache/fs-shot`.
///
/// # Errors
/// `Usage` when none of the three is set to an absolute path (then `--work-dir` is needed).
pub fn default_work_dir(var: impl Fn(&str) -> Option<String>) -> Result<PathBuf, TakeError> {
    let absolute = |name: &str| {
        var(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    absolute("XDG_RUNTIME_DIR")
        .or_else(|| absolute("XDG_CACHE_HOME"))
        .or_else(|| absolute("HOME").map(|home| home.join(".cache")))
        .map(|base| base.join("fs-shot"))
        .ok_or_else(|| {
            TakeError::Usage("no XDG_RUNTIME_DIR, XDG_CACHE_HOME or HOME: give --work-dir".into())
        })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_string())
        }
    }

    #[test]
    fn runtime_dir_comes_first_then_cache_then_home() {
        let all = &[
            ("XDG_RUNTIME_DIR", "/run/u"),
            ("XDG_CACHE_HOME", "/c"),
            ("HOME", "/h"),
        ];
        assert_eq!(
            default_work_dir(env(all)).unwrap(),
            PathBuf::from("/run/u/fs-shot")
        );
        assert_eq!(
            default_work_dir(env(&all[1..])).unwrap(),
            PathBuf::from("/c/fs-shot")
        );
        assert_eq!(
            default_work_dir(env(&all[2..])).unwrap(),
            PathBuf::from("/h/.cache/fs-shot")
        );
    }

    #[test]
    fn nothing_or_a_relative_path_is_refused() {
        assert!(default_work_dir(env(&[])).is_err());
        assert!(default_work_dir(env(&[("XDG_RUNTIME_DIR", "rel")])).is_err());
    }
}
