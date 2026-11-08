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
