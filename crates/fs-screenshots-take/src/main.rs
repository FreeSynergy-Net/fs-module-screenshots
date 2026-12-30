//! `fs-shot`: takes a PNG of one program window in a private virtual X server.
//!
//! Pattern: Entry point (arguments, the real adapter, an exit code).

use std::process::ExitCode;

#[cfg(unix)]
fn take() -> Result<
    (std::path::PathBuf, fs_screenshots_take::display::WindowInfo),
    fs_screenshots_take::TakeError,
> {
    use fs_screenshots_take::cli::parse;
    use fs_screenshots_take::take::take_window;
    use fs_screenshots_take::work_dir::default_work_dir;
    use fs_screenshots_take::x11::XvfbDisplay;

    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let options = parse(&arguments)?;
    let work_dir = match &options.work_dir {
        Some(given) => given.clone(),
        None => default_work_dir(|name| std::env::var(name).ok())?,
    };
    let mut display = XvfbDisplay::new(&work_dir, options.size)?;
    take_window(&mut display, &options.out, &options.program, options.wait)
        .map(|window| (options.out, window))
}

#[cfg(not(unix))]
fn take() -> Result<
    (std::path::PathBuf, fs_screenshots_take::display::WindowInfo),
    fs_screenshots_take::TakeError,
> {
    Err(fs_screenshots_take::TakeError::Display(
        "fs-shot needs a system with X servers (Linux)".into(),
    ))
}

fn main() -> ExitCode {
    match take() {
        Ok((out, window)) => {
            println!("{} ({}x{})", out.display(), window.width, window.height);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("fs-shot: {error}");
            ExitCode::FAILURE
        }
    }
}
