//! Mini fixture for gx tests.

mod reader;
#[cfg(test)]
mod helpers;

pub use reader::Reader;

pub enum Mode {
    Fast,
    Safe,
}

pub trait Source {
    fn open(&self, path: &str) -> Option<Reader>;

    fn name(&self) -> &str {
        "source"
    }
}

pub struct Disk {
    enabled: bool,
}

impl Source for Disk {
    fn open(&self, path: &str) -> Option<Reader> {
        if !self.enabled {
            return None;
        }
        if path.is_empty() {
            return None;
        }
        match Reader::map(path) {
            Ok(r) => Some(r),
            Err(_) => None,
        }
    }
}

pub fn run(src: &dyn Source, path: &str, mode: Mode) -> i32 {
    let reader = match src.open(path) {
        Some(r) => r,
        None => return 2,
    };
    if reader.is_empty() {
        1
    } else if matches!(mode, Mode::Fast) {
        reader.scan_fast()
    } else {
        reader.scan_safe()
    }
}
