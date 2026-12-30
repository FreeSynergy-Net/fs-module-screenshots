//! Starting our own Xvfb with a cookie, and proving that the server we reached is that one.
//!
//! Pattern: Procedure over processes (the choice of the number is `numbers::pick_display`).

use std::fs::File;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use x11rb::reexports::x11rb_protocol::parse_display::ConnectAddress;
use x11rb::rust_connection::{DefaultStream, RustConnection};

use crate::cookie::{Cookie, PROTOCOL};
use crate::error::TakeError;
use crate::numbers::{lock_path, pick_display, proves_ours};
use crate::run_folder::RunFolder;

const FIRST_DISPLAY: u32 = 100;
const TRIES: u32 = 8;
const COME_UP: Duration = Duration::from_secs(10);

/// Our Xvfb process and the connection to it.
pub struct Server {
    /// The Xvfb process; the only server process we stop.
    pub child: Child,
    /// The connection, made with our cookie.
    pub connection: RustConnection,
    /// The display name, for example `:101`.
    pub name: String,
}

/// A command of the run: its own XDG folders, no Wayland, no display of the person.
#[must_use]
pub fn run_command(folder: &RunFolder, program: &str) -> Command {
    let mut command = Command::new(program);
    command.env_remove("WAYLAND_DISPLAY").env_remove("DISPLAY");
    for (key, value) in folder.environment() {
        command.env(key, value);
    }
    command
}

/// A log file in the run folder, as the output of a process.
///
/// # Errors
/// `Io` when the file cannot be made.
pub fn log_file(folder: &RunFolder, name: &str) -> Result<Stdio, TakeError> {
    let path = folder.root().join(name);
    File::create(&path)
        .map(Stdio::from)
        .map_err(|e| TakeError::io(format!("creating {}", path.display()), e))
}

fn busy(number: u32) -> bool {
    Path::new(&format!("/tmp/.X11-unix/X{number}")).exists()
        || Path::new(&lock_path(number)).exists()
}

fn connect(number: u32, cookie: &Cookie) -> Option<RustConnection> {
    let address = ConnectAddress::Socket(format!("/tmp/.X11-unix/X{number}"));
    let (stream, _) = DefaultStream::connect(&address).ok()?;
    RustConnection::connect_to_stream_with_auth_info(
        stream,
        0,
        PROTOCOL.to_vec(),
        cookie.0.to_vec(),
    )
    .ok()
}

/// Starts Xvfb on the first display of ours that comes up; a number taken meanwhile by another process is left to it.
///
/// # Errors
/// `Display` when no server of ours came up.
pub fn start(
    folder: &RunFolder,
    size: (u32, u32),
    cookie: &Cookie,
    authority: &Path,
) -> Result<Server, TakeError> {
    pick_display(FIRST_DISPLAY, TRIES, busy, |number| {
        attempt(folder, size, cookie, authority, number)
    })
}

fn attempt(
    folder: &RunFolder,
    size: (u32, u32),
    cookie: &Cookie,
    authority: &Path,
    number: u32,
) -> Result<Option<Server>, TakeError> {
    let mut command = run_command(folder, "Xvfb");
    command
        .arg(format!(":{number}"))
        .args([
            "-screen",
            "0",
            &format!("{}x{}x24", size.0, size.1),
            "-nolisten",
            "tcp",
            "-auth",
        ])
        .arg(authority)
        .stdin(Stdio::null())
        .stdout(log_file(folder, "xvfb.log")?)
        .stderr(log_file(folder, "xvfb-error.log")?);
    let mut child = command
        .spawn()
        .map_err(|e| TakeError::Display(format!("cannot start Xvfb: {e}")))?;
    let started = Instant::now();
    while started.elapsed() < COME_UP {
        if matches!(child.try_wait(), Ok(Some(_))) {
            return Ok(None);
        }
        if let Some(connection) = connect(number, cookie) {
            let running = matches!(child.try_wait(), Ok(None));
            let lock = std::fs::read_to_string(lock_path(number)).ok();
            if proves_ours(running, lock.as_deref(), child.id()) {
                return Ok(Some(Server {
                    child,
                    connection,
                    name: format!(":{number}"),
                }));
            }
            let _ = child.kill();
            let _ = child.wait();
            return Ok(None);
        }
        sleep(Duration::from_millis(100));
    }
    let _ = child.kill();
    let _ = child.wait();
    Err(TakeError::Display("Xvfb did not come up in time".into()))
}
