//! The command line of `fs-shot`.
//!
//! Pattern: Pure parser (arguments in, options out).

use std::path::PathBuf;
use std::time::Duration;

use crate::error::TakeError;

/// The usage line.
pub const USAGE: &str =
    "fs-shot [--wait SECONDS] [--size WxH] [--work-dir FOLDER] <out.png> -- <program> [args...]";

/// What the person asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// Seconds the program has to draw (default 8).
    pub wait: Duration,
    /// Size of the virtual screen (default 1400x900).
    pub size: (u32, u32),
    /// The folder of the run folders (`--work-dir`); `None` means the default of `work_dir::default_work_dir`.
    pub work_dir: Option<PathBuf>,
    /// The PNG to write.
    pub out: PathBuf,
    /// The program and its arguments.
    pub program: Vec<String>,
}

fn usage(text: &str) -> TakeError {
    TakeError::Usage(format!("{text} ({USAGE})"))
}

fn parse_size(text: &str) -> Result<(u32, u32), TakeError> {
    let (width, height) = text.split_once('x').ok_or_else(|| usage("size is WxH"))?;
    let width: u32 = width.parse().map_err(|_| usage("size is WxH"))?;
    let height: u32 = height.parse().map_err(|_| usage("size is WxH"))?;
    if !(1..=16_384).contains(&width) || !(1..=16_384).contains(&height) {
        return Err(usage("size sides are 1 to 16384"));
    }
    Ok((width, height))
}

fn parse_wait(text: &str) -> Result<Duration, TakeError> {
    let seconds: f64 = text
        .parse()
        .map_err(|_| usage("wait is a number of seconds"))?;
    if !seconds.is_finite() || !(0.0..=600.0).contains(&seconds) {
        return Err(usage("wait is 0 to 600 seconds"));
    }
    Ok(Duration::from_secs_f64(seconds))
}

/// Parses the arguments after the program name.
///
/// # Errors
/// `Usage` for anything unknown or missing.
pub fn parse(arguments: &[String]) -> Result<Options, TakeError> {
    let mut wait = Duration::from_secs(8);
    let mut size = (1400, 900);
    let mut out: Option<PathBuf> = None;
    let mut work_dir: Option<PathBuf> = None;
    let mut iterator = arguments.iter();
    while let Some(argument) = iterator.next() {
        match argument.as_str() {
            "--wait" => {
                wait = parse_wait(
                    iterator
                        .next()
                        .ok_or_else(|| usage("--wait needs a value"))?,
                )?;
            }
            "--size" => {
                size = parse_size(
                    iterator
                        .next()
                        .ok_or_else(|| usage("--size needs a value"))?,
                )?;
            }
            "--work-dir" => {
                let value = iterator
                    .next()
                    .ok_or_else(|| usage("--work-dir needs a value"))?;
                work_dir = Some(PathBuf::from(value));
            }
            "--" => {
                let program: Vec<String> = iterator.cloned().collect();
                let out = out.ok_or_else(|| usage("the output file is missing"))?;
                if program.is_empty() {
                    return Err(usage("the program is missing"));
                }
                return Ok(Options {
                    wait,
                    size,
                    work_dir,
                    out,
                    program,
                });
            }
            other if other.starts_with("--") => {
                return Err(usage(&format!("unknown option {other}")));
            }
            other if out.is_none() => out = Some(PathBuf::from(other)),
            _ => return Err(usage("one output file only; the program comes after `--`")),
        }
    }
    Err(usage("`--` and the program are missing"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn full_line_is_parsed() {
        let options = parse(&args(&[
            "--wait",
            "2.5",
            "--size",
            "800x600",
            "--work-dir",
            "/w",
            "a.png",
            "--",
            "prog",
            "-x",
        ]))
        .unwrap();
        assert_eq!(options.wait, Duration::from_millis(2500));
        assert_eq!(options.size, (800, 600));
        assert_eq!(options.out, PathBuf::from("a.png"));
        assert_eq!(options.work_dir, Some(PathBuf::from("/w")));
        assert_eq!(options.program, args(&["prog", "-x"]));
    }

    #[test]
    fn defaults_apply() {
        let options = parse(&args(&["a.png", "--", "prog"])).unwrap();
        assert_eq!(
            (options.wait, options.size),
            (Duration::from_secs(8), (1400, 900))
        );
    }

    #[test]
    fn bad_lines_are_refused() {
        for bad in [
            &["a.png"][..],
            &["--", "prog"],
            &["a.png", "--"],
            &["--size", "9x", "a.png", "--", "p"],
            &["--wait", "-1", "a.png", "--", "p"],
            &["--zip", "a.png", "--", "p"],
            &["a.png", "b.png", "--", "p"],
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad:?}");
        }
    }
}
