use awm_core::logging::{subscriber, Redacted, RotatingFile, SharedWriter};
use std::io::Write;
use tracing::Level;

#[test]
fn rotates_by_size_and_keeps_a_bounded_number_of_files() {
    let dir = tempfile::tempdir().unwrap();
    let mut log = RotatingFile::new(dir.path(), "awm.log", 100, 3).unwrap();
    for i in 0..30 {
        writeln!(log, "line {i:02} {}", "x".repeat(30)).unwrap();
    }
    log.flush().unwrap();
    let mut names: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["awm.log", "awm.log.1", "awm.log.2"],
        "current plus two rotated, nothing older"
    );
    let current = std::fs::read_to_string(dir.path().join("awm.log")).unwrap();
    assert!(
        current.contains("line 29"),
        "newest lines are in the current file"
    );
    let oldest = std::fs::read_to_string(dir.path().join("awm.log.2")).unwrap();
    assert!(!oldest.contains("line 00"), "the oldest lines were dropped");
}

#[test]
fn rotation_resumes_from_an_existing_file_size() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("awm.log"), "x".repeat(90)).unwrap();
    let mut log = RotatingFile::new(dir.path(), "awm.log", 100, 2).unwrap();
    writeln!(log, "{}", "y".repeat(20)).unwrap();
    assert!(dir.path().join("awm.log.1").exists());
}

#[test]
fn log_files_contain_events_but_never_redacted_values() {
    let dir = tempfile::tempdir().unwrap();
    let writer = SharedWriter::new(RotatingFile::new(dir.path(), "awm.log", 1 << 20, 2).unwrap());
    let secret_note = "my private architecture note: use token sk-abc123";
    tracing::subscriber::with_default(subscriber(writer, Level::INFO), || {
        tracing::info!(note = %Redacted(secret_note), count = 3, "saved note");
        tracing::debug!("below the level, not written");
    });
    let text = std::fs::read_to_string(dir.path().join("awm.log")).unwrap();
    assert!(text.contains("saved note") && text.contains("count=3"));
    assert!(text.contains("[redacted]"));
    assert!(!text.contains("sk-abc123") && !text.contains("architecture note"));
    assert!(!text.contains("below the level"));
    assert!(!text.contains("\u{1b}["), "no ANSI escape codes in files");
}

#[test]
fn redacted_never_prints_its_content() {
    assert_eq!(format!("{}", Redacted("secret")), "[redacted]");
    assert_eq!(format!("{:?}", Redacted("secret")), "[redacted]");
}
