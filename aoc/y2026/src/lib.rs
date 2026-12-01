use std::{fs, path::Path, time::Instant};

/// Reads the contents of an input file under data/ file into a String.
pub fn read_file(path: &str) -> String {
    let fs_path = Path::new("data").join(path);
    fs::read_to_string(fs_path).expect("Failed to read file!")
}

/// A RAII timer implementation, that starts measuring as soon as it is constructed, and writes the
/// duration to stderr once it drops out of scope.
pub struct ScopedTimer<'a> {
    label: &'a str,
    start: Instant,
}

impl<'a> ScopedTimer<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            start: Instant::now(),
        }
    }
}

impl Drop for ScopedTimer<'_> {
    fn drop(&mut self) {
        eprintln!("[{}] Time: {:.3?}", self.label, self.start.elapsed());
    }
}
