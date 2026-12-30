//! The PNG file: checked path, a sibling temporary file, one rename.
//!
//! Pattern: Pure file function (no display involved).

use std::fs::{self, OpenOptions};
use std::io::BufWriter;
use std::path::{Path, PathBuf};

use crate::error::TakeError;

/// Refuses an output path that is a link, a folder or a special file, or whose parent folders (any level) contain a link.
/// A missing path and a regular file pass.
///
/// # Errors
/// `BadOutput` for a link or a bad file type; `Io` when the path cannot be read.
pub fn check_output_path(path: &Path) -> Result<(), TakeError> {
    for parent in path
        .ancestors()
        .skip(1)
        .filter(|p| !p.as_os_str().is_empty())
    {
        match fs::symlink_metadata(parent) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return Err(TakeError::BadOutput(path.to_path_buf()));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(TakeError::io(
                    format!("reading {}", parent.display()),
                    error,
                ));
            }
        }
    }
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_file() => Ok(()),
        Ok(_) => Err(TakeError::BadOutput(path.to_path_buf())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(TakeError::io(format!("reading {}", path.display()), error)),
    }
}

fn sibling_temporary(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    path.with_file_name(format!(".{name}.{}.part", std::process::id()))
}

/// Writes the picture once: into a new sibling file (never an existing one), then a rename onto the path.
/// The temporary file is removed when anything fails.
///
/// # Errors
/// `BadOutput` for a bad path, `BadPixels` for a wrong byte count, `Png` and `Io` for the writing.
pub fn write_png_once(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), TakeError> {
    check_output_path(path)?;
    if u64::from(width) * u64::from(height) * 4 != rgba.len() as u64 {
        return Err(TakeError::BadPixels(
            "rgba length does not match the size".into(),
        ));
    }
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)
            .map_err(|e| TakeError::io(format!("creating {}", parent.display()), e))?;
    }
    let temporary = sibling_temporary(path);
    let result = write_file(&temporary, width, height, rgba).and_then(|()| {
        check_output_path(path)?;
        fs::rename(&temporary, path)
            .map_err(|e| TakeError::io(format!("renaming onto {}", path.display()), e))
    });
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn write_file(temporary: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), TakeError> {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporary)
        .map_err(|e| TakeError::io(format!("creating {}", temporary.display()), e))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|e| TakeError::Png(e.to_string()))?;
    writer
        .write_image_data(rgba)
        .map_err(|e| TakeError::Png(e.to_string()))?;
    writer.finish().map_err(|e| TakeError::Png(e.to_string()))
}
