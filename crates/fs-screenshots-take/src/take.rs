//! The whole take: start, launch, wait, choose, check the size, read, convert, write, stop.
//!
//! Pattern: Use case over the port `display::Display`.

use std::path::Path;
use std::time::Duration;

use crate::choice::biggest;
use crate::display::{Display, WindowInfo};
use crate::error::TakeError;
use crate::output::{check_output_path, write_png_once};
use crate::pixels::{bgrx_to_rgba, check_size};

/// Takes the biggest window of the display into `out`. The display is stopped on every way out.
///
/// Returns the window that was taken.
///
/// # Errors
/// Any refusal of the steps; `NoWindow` when nothing was visible.
pub fn take_window(
    display: &mut dyn Display,
    out: &Path,
    program: &[String],
    wait: Duration,
) -> Result<WindowInfo, TakeError> {
    check_output_path(out)?;
    let result = run(display, out, program, wait);
    display.stop();
    result
}

fn run(
    display: &mut dyn Display,
    out: &Path,
    program: &[String],
    wait: Duration,
) -> Result<WindowInfo, TakeError> {
    display.start()?;
    display.launch(program)?;
    display.wait(wait);
    let window = biggest(&display.windows()?).ok_or(TakeError::NoWindow)?;
    check_size(window.width, window.height)?;
    let image = display.image(&window)?;
    let rgba = bgrx_to_rgba(&image)?;
    write_png_once(out, window.width, window.height, &rgba)?;
    Ok(window)
}
