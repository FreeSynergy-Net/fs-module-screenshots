//! The access cookie of our own X server: random, in a file of mode 0600, used by the server and by every client of the run.
//!
//! Pattern: Value object (the cookie) with a pure encoder.

use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use crate::error::TakeError;

/// The authorisation protocol every X server knows.
pub const PROTOCOL: &[u8] = b"MIT-MAGIC-COOKIE-1";
const WILD_FAMILY: u16 = 0xFFFF;

/// Sixteen random bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cookie(pub [u8; 16]);

impl Cookie {
    /// A new cookie from the system random source.
    ///
    /// # Errors
    /// `Io` when the source cannot be read.
    pub fn generate() -> Result<Self, TakeError> {
        let mut bytes = [0_u8; 16];
        std::fs::File::open("/dev/urandom")
            .and_then(|mut file| file.read_exact(&mut bytes))
            .map_err(|e| TakeError::io("reading /dev/urandom", e))?;
        Ok(Self(bytes))
    }

    /// The content of an authority file with this cookie for any host and any display number (family wild).
    #[must_use]
    pub fn authority_file(&self) -> Vec<u8> {
        let mut bytes = WILD_FAMILY.to_be_bytes().to_vec();
        for field in [&[][..], &[][..], PROTOCOL, &self.0[..]] {
            let length = u16::try_from(field.len()).unwrap_or(0);
            bytes.extend_from_slice(&length.to_be_bytes());
            bytes.extend_from_slice(field);
        }
        bytes
    }

    /// Writes the authority file as a NEW file of mode 0600 (an existing file is never reused).
    ///
    /// # Errors
    /// `Io` when the file exists or cannot be written.
    pub fn write_authority_file(&self, path: &Path) -> Result<(), TakeError> {
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)
            .and_then(|mut file| file.write_all(&self.authority_file()))
            .map_err(|e| TakeError::io(format!("writing {}", path.display()), e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authority_file_has_the_xauthority_layout() {
        let bytes = Cookie([7; 16]).authority_file();
        let mut expected = vec![0xFF, 0xFF, 0, 0, 0, 0, 0, 18];
        expected.extend_from_slice(b"MIT-MAGIC-COOKIE-1");
        expected.extend_from_slice(&[0, 16]);
        expected.extend_from_slice(&[7; 16]);
        assert_eq!(bytes, expected);
    }
}
