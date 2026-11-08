use awm_core::clock::FixedClock;
use awm_core::service::{providers, settings};
use awm_core::{CoreError, Store};

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    (dir, store)
}

#[test]
fn lists_the_seven_builtin_providers_with_domains() {
    let (_d, store) = store();
    let list = providers::list(&store).unwrap();
    assert_eq!(list.len(), 7);
    assert!(list.iter().all(|p| p.is_builtin));
    let claude = list.iter().find(|p| p.id == "claude").unwrap();
    assert_eq!(claude.supported_domains, ["claude.ai"]);
    let custom = list.iter().find(|p| p.id == "custom").unwrap();
    assert!(custom.supported_domains.is_empty());
}

#[test]
fn provider_json_serializes_in_camel_case() {
    let (_d, store) = store();
    let json = serde_json::to_value(&providers::list(&store).unwrap()[0]).unwrap();
    assert!(json.get("supportedDomains").is_some() && json.get("isBuiltin").is_some());
}

#[test]
fn settings_round_trip_and_update_in_place() {
    let (_d, store) = store();
    let clock = FixedClock(1_700_000_000_000);
    assert_eq!(settings::get(&store, "theme").unwrap(), None);

    let saved = settings::set(&store, &clock, "theme", "\"light\"").unwrap();
    assert_eq!(saved.value_json, "\"light\"");
    assert_eq!(saved.trust, "local");
    assert_eq!(saved.updated_at, "2023-11-14T22:13:20.000Z");

    let later = FixedClock(1_700_000_060_000);
    let updated = settings::set(&store, &later, "theme", "\"dark\"").unwrap();
    assert_eq!(updated.value_json, "\"dark\"");
    assert_eq!(updated.updated_at, "2023-11-14T22:14:20.000Z");
    assert_eq!(settings::get(&store, "theme").unwrap().unwrap(), updated);
}

#[test]
fn invalid_input_is_rejected_with_a_validation_error_and_nothing_is_written() {
    let (_d, store) = store();
    let clock = FixedClock(1_700_000_000_000);
    for (key, value) in [("Bad Key", "1"), ("theme", "not json"), ("", "1")] {
        let err = settings::set(&store, &clock, key, value).unwrap_err();
        assert!(matches!(err, CoreError::Validation(_)), "{key:?}/{value:?}");
        assert_eq!(err.code(), "validation");
    }
    assert!(
        settings::get(&store, "Bad Key").is_err(),
        "reads validate the key too"
    );
    let count: i64 = store
        .with_conn(|c| {
            Ok(
                c.query_row("SELECT COUNT(*) FROM application_settings", [], |r| {
                    r.get(0)
                })?,
            )
        })
        .unwrap();
    assert_eq!(count, 0);
}
