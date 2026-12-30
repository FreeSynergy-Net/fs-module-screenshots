//! The real adapter: its own Xvfb, the program inside it, the pixels over the X protocol (x11rb).
//!
//! Pattern: Adapter (real) of the port `display::Display`.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt, ImageFormat, ImageOrder, MapState};
use x11rb::rust_connection::RustConnection;

use crate::display::{Bgrx, Display, WindowInfo};
use crate::error::TakeError;
use crate::pixels::check_size;
use crate::run_folder::RunFolder;

const FIRST_DISPLAY: u32 = 100;
const TRIES: u32 = 8;
const COME_UP: Duration = Duration::from_secs(10);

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

    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command.env_remove("WAYLAND_DISPLAY").env_remove("DISPLAY");
        for (key, value) in self.folder.environment() {
            command.env(key, value);
        }
        command
    }

    fn log(&self, name: &str) -> Result<Stdio, TakeError> {
        let path: PathBuf = self.folder.root().join(name);
        File::create(&path)
            .map(Stdio::from)
            .map_err(|e| TakeError::io(format!("creating {}", path.display()), e))
    }

    fn try_display(&mut self, number: u32) -> Result<bool, TakeError> {
        let (width, height) = self.size;
        let mut command = self.command("Xvfb");
        command
            .arg(format!(":{number}"))
            .args([
                "-screen",
                "0",
                &format!("{width}x{height}x24"),
                "-nolisten",
                "tcp",
            ])
            .stdin(Stdio::null())
            .stdout(self.log("xvfb.log")?)
            .stderr(self.log("xvfb-error.log")?);
        let mut child = command
            .spawn()
            .map_err(|e| TakeError::Display(format!("cannot start Xvfb: {e}")))?;
        let name = format!(":{number}");
        let started = Instant::now();
        while started.elapsed() < COME_UP {
            if matches!(child.try_wait(), Ok(Some(_))) {
                return Ok(false);
            }
            if let Ok(connected) = x11rb::connect(Some(&name)) {
                self.connection = Some(connected);
                self.server = Some(child);
                self.name = name;
                return Ok(true);
            }
            sleep(Duration::from_millis(100));
        }
        let _ = child.kill();
        let _ = child.wait();
        Err(TakeError::Display("Xvfb did not come up in time".into()))
    }

    fn connection(&self) -> Result<&(RustConnection, usize), TakeError> {
        self.connection
            .as_ref()
            .ok_or_else(|| TakeError::Display("the display is not started".into()))
    }
}

fn busy(number: u32) -> bool {
    Path::new(&format!("/tmp/.X11-unix/X{number}")).exists()
        || Path::new(&format!("/tmp/.X{number}-lock")).exists()
}

fn display_error(error: impl std::fmt::Display) -> TakeError {
    TakeError::Display(error.to_string())
}

impl Display for XvfbDisplay {
    fn start(&mut self) -> Result<(), TakeError> {
        let mut number = FIRST_DISPLAY;
        for _ in 0..TRIES {
            while busy(number) {
                number += 1;
            }
            if self.try_display(number)? {
                return Ok(());
            }
            number += 1;
        }
        Err(TakeError::Display(
            "Xvfb exited on every display tried".into(),
        ))
    }

    fn launch(&mut self, program: &[String]) -> Result<(), TakeError> {
        let (file, arguments) = program
            .split_first()
            .ok_or_else(|| TakeError::Program("no program given".into()))?;
        let mut command = self.command(file);
        command
            .args(arguments)
            .env("DISPLAY", &self.name)
            .stdin(Stdio::null())
            .stdout(self.log("app.log")?)
            .stderr(self.log("app-error.log")?);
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
        for mut child in [self.program.take(), self.server.take()]
            .into_iter()
            .flatten()
        {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for XvfbDisplay {
    fn drop(&mut self) {
        self.stop();
    }
}
