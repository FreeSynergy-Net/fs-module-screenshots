//! The adapter for rows: a display that answers from a list, starts no process.
//!
//! Pattern: Adapter (fake) of the port `display::Display`.

use std::time::Duration;

use crate::display::{Bgrx, Display, WindowInfo};
use crate::error::TakeError;

/// A display with fixed windows. It records what was asked, so a row can see the order of the calls.
#[derive(Debug, Default)]
pub struct FakeDisplay {
    /// The windows it reports.
    pub windows: Vec<WindowInfo>,
    /// The fill byte of every pixel byte of an image (blue, green, red come from `colour`).
    pub colour: [u8; 3],
    /// The calls seen, in order.
    pub calls: Vec<String>,
    /// When set, `start` fails with this text.
    pub fail_start: Option<String>,
    /// How many images were really made (a refused window makes none).
    pub images_made: usize,
}

impl Display for FakeDisplay {
    fn start(&mut self) -> Result<(), TakeError> {
        self.calls.push("start".into());
        self.fail_start
            .clone()
            .map_or(Ok(()), |text| Err(TakeError::Display(text)))
    }

    fn launch(&mut self, program: &[String]) -> Result<(), TakeError> {
        self.calls.push(format!("launch {}", program.join(" ")));
        Ok(())
    }

    fn wait(&mut self, _time: Duration) {
        self.calls.push("wait".into());
    }

    fn windows(&mut self) -> Result<Vec<WindowInfo>, TakeError> {
        self.calls.push("windows".into());
        Ok(self.windows.clone())
    }

    fn image(&mut self, window: &WindowInfo) -> Result<Bgrx, TakeError> {
        self.calls.push(format!("image {}", window.id));
        self.images_made += 1;
        let [blue, green, red] = self.colour;
        let count = usize::try_from(window.area()).unwrap_or(0);
        let bytes = (0..count).flat_map(|_| [blue, green, red, 0]).collect();
        Ok(Bgrx {
            width: window.width,
            height: window.height,
            bytes,
        })
    }

    fn stop(&mut self) {
        self.calls.push("stop".into());
    }
}
