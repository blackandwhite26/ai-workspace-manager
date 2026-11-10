//! Input rules shared with the UI. The TypeScript mirror lives in `packages/shared-validation`;
//! both are tested against `packages/shared-validation/fixtures/validation-cases.json`.
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{field} {reason}")]
pub struct ValidationError {
    pub field: &'static str,
    pub reason: &'static str,
}

fn invalid(field: &'static str, reason: &'static str) -> ValidationError {
    ValidationError { field, reason }
}

/// For a value outside a closed set (priority, phase, status, note kind).
pub fn invalid_value(field: &'static str) -> ValidationError {
    invalid(field, "is not a valid value")
}

pub const MAX_NAME_CHARS: usize = 100;
pub const MAX_SETTING_KEY_LEN: usize = 64;
pub const MAX_SETTING_VALUE_BYTES: usize = 64 * 1024;

/// `^[a-z][a-z0-9_.]{0,63}$`
pub fn setting_key(key: &str) -> Result<&str, ValidationError> {
    let mut chars = key.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() => {}
        _ => return Err(invalid("setting key", "must start with a lowercase letter")),
    }
    if key.len() > MAX_SETTING_KEY_LEN {
        return Err(invalid("setting key", "is too long"));
    }
    if !chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.') {
        return Err(invalid(
            "setting key",
            "may only contain a-z, 0-9, underscore and dot",
        ));
    }
    Ok(key)
}

fn is_blank_char(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

/// Trims whitespace (including BOM, to match JavaScript), then requires 1 to 100 characters
/// (Unicode code points) with no control characters.
pub fn entity_name(name: &str) -> Result<String, ValidationError> {
    let trimmed = name.trim_matches(is_blank_char);
    if trimmed.is_empty() {
        return Err(invalid("name", "must not be empty"));
    }
    if trimmed.chars().count() > MAX_NAME_CHARS {
        return Err(invalid("name", "is too long"));
    }
    if trimmed.chars().any(|c| c <= '\u{1f}' || c == '\u{7f}') {
        return Err(invalid("name", "must not contain control characters"));
    }
    Ok(trimmed.to_owned())
}

/// A setting value must be valid JSON and at most 64 KB.
pub fn json_value(raw: &str) -> Result<(), ValidationError> {
    if raw.len() > MAX_SETTING_VALUE_BYTES {
        return Err(invalid("setting value", "is too large"));
    }
    serde_json::from_str::<serde_json::Value>(raw)
        .map(|_| ())
        .map_err(|_| invalid("setting value", "must be valid JSON"))
}

/// `Default` or `Profile <digits>`. The same rule the launcher and the Local State parser apply.
pub fn chrome_profile_directory(name: &str) -> Result<&str, ValidationError> {
    if crate::chrome::local_state::is_profile_directory(name) {
        Ok(name)
    } else {
        Err(invalid(
            "Chrome profile",
            "must be 'Default' or 'Profile <number>'",
        ))
    }
}

/// Optional free-text label: empty becomes `None`, otherwise the same rules as a name.
pub fn optional_label(label: Option<&str>) -> Result<Option<String>, ValidationError> {
    match label.map(|l| l.trim_matches(is_blank_char)) {
        None | Some("") => Ok(None),
        Some(l) => entity_name(l).map(Some),
    }
}

pub const MAX_DESCRIPTION_CHARS: usize = 2000;
pub const MAX_NOTE_CHARS: usize = 20_000;

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        _ => 28,
    }
}

/// `YYYY-MM-DD`, a real calendar date, years 1000 to 9999.
pub fn date_only(value: &str) -> Result<&str, ValidationError> {
    let b = value.as_bytes();
    let shape_ok = b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit());
    if !shape_ok {
        return Err(invalid("date", "must be formatted YYYY-MM-DD"));
    }
    let year: u32 = value[0..4].parse().unwrap_or(0);
    let month: u32 = value[5..7].parse().unwrap_or(0);
    let day: u32 = value[8..10].parse().unwrap_or(0);
    if year < 1000 || !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
        return Err(invalid("date", "is not a valid calendar date"));
    }
    Ok(value)
}

pub fn optional_date(value: Option<&str>) -> Result<Option<String>, ValidationError> {
    match value.map(str::trim) {
        None | Some("") => Ok(None),
        Some(v) => date_only(v).map(|d| Some(d.to_owned())),
    }
}

/// Multi-line text without control characters other than newline, carriage return and tab.
fn clean_multiline(text: &str, field: &'static str, max: usize) -> Result<(), ValidationError> {
    if text.chars().count() > max {
        return Err(invalid(field, "is too long"));
    }
    if text
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
    {
        return Err(invalid(field, "must not contain control characters"));
    }
    Ok(())
}

/// Optional description: empty becomes `None`.
pub fn description(text: Option<&str>) -> Result<Option<String>, ValidationError> {
    match text.map(|t| t.trim_matches(is_blank_char)) {
        None | Some("") => Ok(None),
        Some(t) => {
            clean_multiline(t, "description", MAX_DESCRIPTION_CHARS).map(|()| Some(t.to_owned()))
        }
    }
}

/// A note body must contain something other than whitespace.
pub fn note_body(text: &str) -> Result<&str, ValidationError> {
    if text.trim_matches(is_blank_char).is_empty() {
        return Err(invalid("note", "must not be empty"));
    }
    clean_multiline(text, "note", MAX_NOTE_CHARS)?;
    Ok(text)
}
