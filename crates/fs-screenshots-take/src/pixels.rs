//! Pixel conversion and the size cap.
//!
//! Pattern: Pure functions.

use crate::display::Bgrx;
use crate::error::TakeError;

/// The cap: a window of more pixels than this is refused before any pixel is read (64 megapixels).
pub const MAX_PIXELS: u64 = 64 * 1_000_000;

/// Refuses an empty window and a window above the cap.
///
/// # Errors
/// `TooLarge` above the cap, `BadPixels` for a side of zero.
pub fn check_size(width: u32, height: u32) -> Result<(), TakeError> {
    if width == 0 || height == 0 {
        return Err(TakeError::BadPixels("the window has no pixels".into()));
    }
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(TakeError::TooLarge {
            width,
            height,
            limit: MAX_PIXELS,
        });
    }
    Ok(())
}

/// Converts blue-green-red-unused pixels into red-green-blue-alpha rows; alpha is always opaque.
///
/// # Errors
/// `BadPixels` when the byte count is not `width * height * 4`.
pub fn bgrx_to_rgba(image: &Bgrx) -> Result<Vec<u8>, TakeError> {
    check_size(image.width, image.height)?;
    let expected = u64::from(image.width) * u64::from(image.height) * 4;
    if image.bytes.len() as u64 != expected {
        return Err(TakeError::BadPixels(format!(
            "{} bytes, expected {expected}",
            image.bytes.len()
        )));
    }
    let mut rgba = Vec::with_capacity(image.bytes.len());
    let (pixels, _) = image.bytes.as_chunks::<4>();
    for &[blue, green, red, _] in pixels {
        rgba.extend_from_slice(&[red, green, blue, 255]);
    }
    Ok(rgba)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_rows_swap_blue_and_red_and_set_alpha() {
        let image = Bgrx {
            width: 2,
            height: 2,
            bytes: vec![1, 2, 3, 0, 4, 5, 6, 9, 7, 8, 9, 0, 10, 11, 12, 0],
        };
        let rgba = bgrx_to_rgba(&image).unwrap();
        assert_eq!(
            rgba,
            vec![3, 2, 1, 255, 6, 5, 4, 255, 9, 8, 7, 255, 12, 11, 10, 255]
        );
    }

    #[test]
    fn wrong_byte_count_is_refused() {
        let image = Bgrx {
            width: 2,
            height: 1,
            bytes: vec![0; 7],
        };
        assert!(matches!(bgrx_to_rgba(&image), Err(TakeError::BadPixels(_))));
    }

    #[test]
    fn cap_is_checked_before_any_allocation() {
        assert!(check_size(8000, 8000).is_ok());
        assert!(matches!(
            check_size(8001, 8000),
            Err(TakeError::TooLarge { .. })
        ));
        assert!(matches!(
            check_size(u32::MAX, u32::MAX),
            Err(TakeError::TooLarge { .. })
        ));
        assert!(check_size(0, 5).is_err());
    }
}
