//! The real adapter: its own Xvfb, the program inside it, the pixels over the X protocol (x11rb).
//!
//! Pattern: Adapter (real) of the port `display::Display`.

use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Stdio};
use std::thread::sleep;
use std::time::Duration;

use rustix::process::{Pid, Signal, kill_process_group};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt, ImageFormat, ImageOrder, MapState};
use x11rb::rust_connection::RustConnection;

use crate::cookie::Cookie;
use crate::display::{Bgrx, Display, WindowInfo};
use crate::error::TakeError;
use crate::pixels::check_size;
use crate::run_folder::RunFolder;
use crate::server;

/// An Xvfb of its own plus the program running in it. Only these two processes are ever stopped.
pub struct XvfbDisplay {
    folder: RunFolder,
    size: (u32, u32),
    server: Option<Child>,
    program: Option<Child>,
    connection: Option<(RustConnection, usize)>,
    name: String,
}

impl XvfbDisplay {
    /// Prepares the run folder below `base`; nothing is started yet.
    ///
    /// # Errors
    /// `Io` when the run folder cannot be made.
    pub fn new(base: &Path, size: (u32, u32)) -> Result<Self, TakeError> {
        Ok(Self {
            folder: RunFolder::create(base)?,
            size,
            server: None,
            program: None,
            connection: None,
            name: String::new(),
        })
    }

    fn connection(&self) -> Result<&(RustConnection, usize), TakeError> {
        self.connection
            .as_ref()
            .ok_or_else(|| TakeError::Display("the display is not started".into()))
    }
}

/// Stops a program with everything it started: its whole process group.
fn kill_group(child: &mut Child) {
    if let Some(group) = i32::try_from(child.id()).ok().and_then(Pid::from_raw) {
        let _ = kill_process_group(group, Signal::KILL);
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn display_error(error: impl std::fmt::Display) -> TakeError {
    TakeError::Display(error.to_string())
}

impl Display for XvfbDisplay {
    fn start(&mut self) -> Result<(), TakeError> {
        let cookie = Cookie::generate()?;
        let authority = self.folder.root().join("xauthority");
        cookie.write_authority_file(&authority)?;
        let server = server::start(&self.folder, self.size, &cookie, &authority)?;
        self.connection = Some((server.connection, 0));
        self.name = server.name;
        self.server = Some(server.child);
        Ok(())
    }

    fn launch(&mut self, program: &[String]) -> Result<(), TakeError> {
        let (file, arguments) = program
            .split_first()
            .ok_or_else(|| TakeError::Program("no program given".into()))?;
        let mut command = server::run_command(&self.folder, file);
        command
            .args(arguments)
            .env("DISPLAY", &self.name)
            .env("XAUTHORITY", self.folder.root().join("xauthority"))
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(server::log_file(&self.folder, "app.log")?)
            .stderr(server::log_file(&self.folder, "app-error.log")?);
        let child = command
            .spawn()
            .map_err(|e| TakeError::Program(format!("cannot start {file}: {e}")))?;
        self.program = Some(child);
        Ok(())
    }

    fn wait(&mut self, time: Duration) {
        sleep(time);
    }

    fn windows(&mut self) -> Result<Vec<WindowInfo>, TakeError> {
        let (connection, screen) = self.connection()?;
        let root = connection.setup().roots[*screen].root;
        let children = connection
            .query_tree(root)
            .map_err(display_error)?
            .reply()
            .map_err(display_error)?
            .children;
        let mut found = Vec::new();
        for id in children {
            let attributes = connection
                .get_window_attributes(id)
                .map_err(display_error)?
                .reply()
                .map_err(display_error)?;
            if attributes.map_state != MapState::VIEWABLE {
                continue;
            }
            let geometry = connection
                .get_geometry(id)
                .map_err(display_error)?
                .reply()
                .map_err(display_error)?;
            found.push(WindowInfo {
                id,
                width: u32::from(geometry.width),
                height: u32::from(geometry.height),
            });
        }
        Ok(found)
    }

    fn image(&mut self, window: &WindowInfo) -> Result<Bgrx, TakeError> {
        check_size(window.width, window.height)?;
        let (connection, _) = self.connection()?;
        let width = u16::try_from(window.width).map_err(display_error)?;
        let height = u16::try_from(window.height).map_err(display_error)?;
        let reply = connection
            .get_image(
                ImageFormat::Z_PIXMAP,
                window.id,
                0,
                0,
                width,
                height,
                u32::MAX,
            )
            .map_err(display_error)?
            .reply()
            .map_err(display_error)?;
        let setup = connection.setup();
        let format = setup.pixmap_formats.iter().find(|f| f.depth == reply.depth);
        if setup.image_byte_order != ImageOrder::LSB_FIRST
            || format.is_none_or(|f| f.bits_per_pixel != 32)
        {
            return Err(TakeError::BadPixels(
                "only 32 bits per pixel, least significant byte first, is supported".into(),
            ));
        }
        Ok(Bgrx {
            width: window.width,
            height: window.height,
            bytes: reply.data,
        })
    }

    fn stop(&mut self) {
        self.connection = None;
        if let Some(mut program) = self.program.take() {
            kill_group(&mut program);
        }
        if let Some(mut server) = self.server.take() {
            let _ = server.kill();
            let _ = server.wait();
        }
    }
}

impl Drop for XvfbDisplay {
    fn drop(&mut self) {
        self.stop();
    }
}
