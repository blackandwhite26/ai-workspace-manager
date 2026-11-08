//! Structured local logs with size-based rotation. No telemetry; nothing leaves the machine.
//! Sensitive values (notes, titles, settings, paths from imports) must be wrapped in [`Redacted`].
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tracing::Level;
use tracing_subscriber::fmt::MakeWriter;

pub const LOG_FILE: &str = "awm.log";
const MAX_BYTES: u64 = 1024 * 1024;
const MAX_FILES: usize = 5;

/// Prints `[redacted]` instead of the value, so it can never reach a log file.
pub struct Redacted<T>(pub T);

impl<T> fmt::Debug for Redacted<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

impl<T> fmt::Display for Redacted<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

/// Appends to `<dir>/<base>` and rotates to `<base>.1`, `<base>.2`, ... keeping `max_files` files in total.
pub struct RotatingFile {
    dir: PathBuf,
    base: String,
    max_bytes: u64,
    max_files: usize,
    file: File,
    size: u64,
}

impl RotatingFile {
    pub fn new(dir: &Path, base: &str, max_bytes: u64, max_files: usize) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        let path = dir.join(base);
        let file = OpenOptions::new().create(true).append(true).open(&path)?;
        let size = file.metadata()?.len();
        Ok(Self {
            dir: dir.to_path_buf(),
            base: base.to_owned(),
            max_bytes,
            max_files: max_files.max(1),
            file,
            size,
        })
    }

    fn rotate(&mut self) -> io::Result<()> {
        self.file.flush()?;
        let numbered = |i: usize| self.dir.join(format!("{}.{i}", self.base));
        let oldest = self.max_files - 1;
        if oldest == 0 {
            // Single-file mode: truncate in place.
            self.file = File::create(self.dir.join(&self.base))?;
            self.size = 0;
            return Ok(());
        }
        let _ = fs::remove_file(numbered(oldest));
        for i in (1..oldest).rev() {
            if numbered(i).exists() {
                fs::rename(numbered(i), numbered(i + 1))?;
            }
        }
        fs::rename(self.dir.join(&self.base), numbered(1))?;
        self.file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.dir.join(&self.base))?;
        self.size = 0;
        Ok(())
    }
}

impl Write for RotatingFile {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.size > 0 && self.size + buf.len() as u64 > self.max_bytes {
            self.rotate()?;
        }
        let n = self.file.write(buf)?;
        self.size += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

#[derive(Clone)]
pub struct SharedWriter(Arc<Mutex<RotatingFile>>);

impl SharedWriter {
    pub fn new(file: RotatingFile) -> Self {
        Self(Arc::new(Mutex::new(file)))
    }
}

impl Write for SharedWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap_or_else(|p| p.into_inner()).write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.lock().unwrap_or_else(|p| p.into_inner()).flush()
    }
}

impl<'a> MakeWriter<'a> for SharedWriter {
    type Writer = SharedWriter;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

pub fn subscriber(writer: SharedWriter, level: Level) -> impl tracing::Subscriber + Send + Sync {
    tracing_subscriber::fmt()
        .with_writer(writer)
        .with_max_level(level)
        .with_ansi(false)
        .with_target(false)
        .finish()
}

fn level_from_env() -> Level {
    match std::env::var("AWM_LOG").ok().as_deref() {
        Some("error") => Level::ERROR,
        Some("warn") => Level::WARN,
        Some("debug") => Level::DEBUG,
        Some("trace") => Level::TRACE,
        _ => Level::INFO,
    }
}

/// Installs the global logger once. Later calls are ignored (returns Ok).
pub fn init(log_dir: &Path) -> io::Result<()> {
    let writer = SharedWriter::new(RotatingFile::new(log_dir, LOG_FILE, MAX_BYTES, MAX_FILES)?);
    let _ = tracing::subscriber::set_global_default(subscriber(writer, level_from_env()));
    Ok(())
}
