//! `fs-shot`: takes a PNG of one program window in a private virtual X server.
//!
//! Pattern: Entry point (arguments, the real adapter, an exit code).

use std::path::Path;
use std::process::ExitCode;

use fs_screenshots_take::cli::parse;
use fs_screenshots_take::run_folder::DEFAULT_BASE;
use fs_screenshots_take::take::take_window;
use fs_screenshots_take::x11::XvfbDisplay;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let result = parse(&arguments).and_then(|options| {
        let mut display = XvfbDisplay::new(Path::new(DEFAULT_BASE), options.size)?;
        take_window(&mut display, &options.out, &options.program, options.wait)
            .map(|window| (options.out, window))
    });
    match result {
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
