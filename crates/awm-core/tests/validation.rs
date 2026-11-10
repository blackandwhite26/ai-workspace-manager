//! Contract test: the same cases are run by the TypeScript mirror in packages/shared-validation.
use awm_core::validation;
use serde_json::Value;

fn cases() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packages/shared-validation/fixtures/validation-cases.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).expect("fixture file")).unwrap()
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn setting_keys_follow_the_shared_contract() {
    let c = &cases()["settingKey"];
    for k in strings(&c["valid"]) {
        assert!(validation::setting_key(&k).is_ok(), "{k:?} should be valid");
    }
    for k in strings(&c["invalid"]) {
        assert!(
            validation::setting_key(&k).is_err(),
            "{k:?} should be invalid"
        );
    }
}

#[test]
fn entity_names_follow_the_shared_contract() {
    let c = &cases()["entityName"];
    for item in c["valid"].as_array().unwrap() {
        let (input, expected) = (
            item["input"].as_str().unwrap(),
            item["normalized"].as_str().unwrap(),
        );
        assert_eq!(
            validation::entity_name(input).as_deref(),
            Ok(expected),
            "{input:?}"
        );
    }
    for n in strings(&c["invalid"]) {
        assert!(
            validation::entity_name(&n).is_err(),
            "{n:?} should be invalid"
        );
    }
}

#[test]
fn json_values_follow_the_shared_contract() {
    let c = &cases()["jsonValue"];
    for v in strings(&c["valid"]) {
        assert!(validation::json_value(&v).is_ok(), "{v:?}");
    }
    for v in strings(&c["invalid"]) {
        assert!(validation::json_value(&v).is_err(), "{v:?}");
    }
    let big = format!("\"{}\"", "x".repeat(validation::MAX_SETTING_VALUE_BYTES));
    assert!(validation::json_value(&big).is_err(), "over 64 KB");
}

#[test]
fn chrome_profile_directories_follow_the_shared_contract() {
    let c = &cases()["chromeProfileDirectory"];
    for k in strings(&c["valid"]) {
        assert!(
            validation::chrome_profile_directory(&k).is_ok(),
            "{k:?} should be valid"
        );
    }
    for k in strings(&c["invalid"]) {
        assert!(
            validation::chrome_profile_directory(&k).is_err(),
            "{k:?} should be invalid"
        );
    }
}

#[test]
fn dates_follow_the_shared_contract() {
    let c = &cases()["dateOnly"];
    for v in strings(&c["valid"]) {
        assert!(validation::date_only(&v).is_ok(), "{v:?} should be valid");
    }
    for v in strings(&c["invalid"]) {
        assert!(
            validation::date_only(&v).is_err(),
            "{v:?} should be invalid"
        );
    }
}
