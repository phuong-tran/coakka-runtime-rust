//! Integrity checks shared by the Cargo build and automatic runtime selection.
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

pub(crate) fn verify(path: &Path, bytes: u64, sha256: &str) -> io::Result<()> {
    let file = File::open(path)?;
    let info = file.metadata()?;
    if !info.is_file() || info.len() != bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unexpected runtime image size",
        ));
    }

    // Bound both scratch memory and reads, including a file growing during a check.
    let mut reader = file.take(bytes + 1);
    let mut digest = Sha256::new();
    let read = io::copy(&mut reader, &mut digest)?;
    if read != bytes || format!("{:x}", digest.finalize()) != sha256 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "runtime image SHA-256 mismatch",
        ));
    }
    Ok(())
}
