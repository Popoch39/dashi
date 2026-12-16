//! Writing a file whole or not at all: an app that stops halfway through leaves the file as it was.

use std::{ffi::OsString, fs, io, path::Path, process};

/// Writes `content` beside `file` first, then puts it in its place. The folder of `file` is made
/// when it is missing.
///
/// # Errors
///
/// When the folder or the file cannot be written.
pub fn write_atomically(file: &Path, content: &[u8]) -> io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut beside = OsString::from(file);
    // Another Dashi may write the same file at the same time.
    beside.push(format!(".{}.part", process::id()));
    fs::write(&beside, content)?;
    fs::rename(&beside, file)
}
