//! Takes a PNG of one program window inside a private virtual X server.
//!
//! The parts: `display` (the port and the window facts), `x11` (the real adapter), `fake` (the adapter for rows),
//! `pixels`, `choice` and `output` (the pure parts), `take` (the whole take), `cli` (the arguments).

pub mod choice;
pub mod cli;
#[cfg(unix)]
pub mod cookie;
pub mod display;
pub mod error;
pub mod fake;
pub mod numbers;
pub mod output;
pub mod pixels;
pub mod run_folder;
#[cfg(unix)]
pub mod server;
pub mod take;
pub mod work_dir;
#[cfg(unix)]
pub mod x11;

pub use error::TakeError;
