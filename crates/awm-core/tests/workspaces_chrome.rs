use awm_core::chrome::env::MemoryEnvironment;
use awm_core::chrome::launch::RecordingRunner;
use awm_core::clock::FixedClock;
use awm_core::service::chrome::{self, ChromePaths};
use awm_core::service::workspaces::{self, RegisterInput, UpdateInput};
use awm_core::{CoreError, Store};
use std::ffi::OsString;
use std::path::PathBuf;

const LOCAL: &str = "/fake/AppData/Local";
const CLOCK: FixedClock = FixedClock(1_793_952_000_000);
const LOCAL_STATE: &str = r#"{"profile":{"info_cache":{
  "Default":{"name":"Personal","user_name":"me@example.com"},
  "Profile 1":{"name":"Work"},
  "Profile 2":{"name":"Work"}},
  "last_used":"Default","profiles_order":["Default","Profile 1","Profile 2"]}}"#;

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(dir.path()).unwrap();
    (dir, s)
}

fn user_data() -> PathBuf {
    PathBuf::from(LOCAL)
        .join("Google")
        .join("Chrome")
        .join("User Data")
}

fn machine(profiles: &[&str]) -> MemoryEnvironment {
    let exe = PathBuf::from(LOCAL)
        .join("Google")
        .join("Chrome")
        .join("Application")
        .join("chrome.exe");
    let ud = user_data();
    let mut env = MemoryEnvironment::new()
        .with_var("LOCALAPPDATA", LOCAL)
        .with_file(exe, "")
        .with_dir(&ud)
        .with_file(ud.join("Local State"), LOCAL_STATE);
    for p in profiles {
        env = env.with_dir(ud.join(p));
    }
    env
}

fn register(
    store: &Store,
    dir: &str,
    name: &str,
    provider: &str,
) -> Result<awm_core::repo::workspaces::Workspace, CoreError> {
    workspaces::register(
        store,
        &CLOCK,
        RegisterInput {
            name: name.into(),
            provider_id: provider.into(),
            chrome_profile_directory: dir.into(),
            chrome_profile_name: Some("Work".into()),
            account_label: Some("  main account ".into()),
        },
    )
}

// ---------- workspaces ----------

#[test]
fn registers_a_profile_as_a_workspace_with_an_empty_active_project() {
    let (_d, s) = store();
    let w = register(&s, "Profile 1", "  Claude (work)  ", "claude").unwrap();
    assert_eq!(w.name, "Claude (work)");
    assert_eq!(w.provider_account_label.as_deref(), Some("main account"));
    assert_eq!(w.chrome_profile_directory, "Profile 1");
    assert!(w.is_enabled && w.monitoring_enabled);
    assert_eq!(w.created_at, "2026-11-06T08:00:00.000Z");

    let active: Option<String> = s
        .with_conn(|c| {
            Ok(c.query_row(
                "SELECT active_project_id FROM workspace_project_state WHERE workspace_id = ?1",
                [&w.id],
                |r| r.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(active, None);
    assert_eq!(workspaces::list(&s).unwrap(), vec![w]);
}

#[test]
fn rejects_invalid_registrations_without_writing_anything() {
    let (_d, s) = store();
    for (dir, name, provider) in [
        ("Profile 1; calc", "ok", "claude"),
        ("Guest Profile", "ok", "claude"),
        ("Profile 1", "   ", "claude"),
        ("Profile 1", "ok", "not-a-provider"),
    ] {
        let err = register(&s, dir, name, provider).unwrap_err();
        assert_eq!(err.code(), "validation", "{dir:?}/{name:?}/{provider:?}");
    }
    assert!(workspaces::list(&s).unwrap().is_empty());
}

#[test]
fn a_profile_can_only_belong_to_one_workspace() {
    let (_d, s) = store();
    register(&s, "Profile 1", "First", "claude").unwrap();
    let err = register(&s, "Profile 1", "Second", "chatgpt").unwrap_err();
    assert!(matches!(&err, CoreError::Conflict(m) if m.contains("First")));
    assert_eq!(workspaces::list(&s).unwrap().len(), 1);
}

#[test]
fn updates_name_provider_and_label_and_reports_unknown_workspaces() {
    let (_d, s) = store();
    let w = register(&s, "Default", "Old name", "claude").unwrap();
    let later = FixedClock(1_793_952_060_000);
    let updated = workspaces::update(
        &s,
        &later,
        &w.id,
        UpdateInput {
            name: "New name".into(),
            provider_id: "gemini".into(),
            account_label: None,
        },
    )
    .unwrap();
    assert_eq!(
        (updated.name.as_str(), updated.provider_id.as_str()),
        ("New name", "gemini")
    );
    assert_eq!(updated.provider_account_label, None);
    assert_eq!(updated.updated_at, "2026-11-06T08:01:00.000Z");
    assert_eq!(
        updated.chrome_profile_directory, "Default",
        "the profile cannot be changed by an edit"
    );

    let err = workspaces::update(
        &s,
        &later,
        "missing",
        UpdateInput {
            name: "x".into(),
            provider_id: "claude".into(),
            account_label: None,
        },
    )
    .unwrap_err();
    assert_eq!(err.code(), "not_found");
    let err = workspaces::update(
        &s,
        &later,
        &w.id,
        UpdateInput {
            name: "x".into(),
            provider_id: "nope".into(),
            account_label: None,
        },
    )
    .unwrap_err();
    assert_eq!(err.code(), "validation");
}

// ---------- status ----------

#[test]
fn status_joins_discovered_profiles_with_registered_workspaces() {
    let (_d, s) = store();
    register(&s, "Profile 1", "Claude (work)", "claude").unwrap();
    let st = chrome::status(&s, &machine(&["Default", "Profile 1", "Profile 2"])).unwrap();

    assert!(st.executable.is_some() && st.executable_problem.is_none());
    assert!(st.user_data_dir.is_some() && st.user_data_problem.is_none());
    let registered: Vec<_> = st
        .profiles
        .iter()
        .map(|p| {
            (
                p.profile.directory.as_str(),
                p.workspace.as_ref().map(|w| w.name.as_str()),
            )
        })
        .collect();
    assert_eq!(
        registered,
        [
            ("Default", None),
            ("Profile 1", Some("Claude (work)")),
            ("Profile 2", None)
        ]
    );
    assert!(st.missing_profiles.is_empty());
    assert!(st.profiles[1].profile.duplicate_display_name);
}

#[test]
fn status_reports_registered_workspaces_whose_profile_disappeared() {
    let (_d, s) = store();
    let gone = register(&s, "Profile 2", "Gone", "claude").unwrap();
    register(&s, "Profile 1", "Still here", "chatgpt").unwrap();
    // Profile 2 is still listed in Local State but its directory was deleted
    let st = chrome::status(&s, &machine(&["Default", "Profile 1"])).unwrap();
    assert_eq!(st.missing_profiles.len(), 1);
    assert_eq!(st.missing_profiles[0].workspace_id, gone.id);

    // A registered profile that vanished from Local State entirely is also reported
    let (_d2, s2) = store();
    register(&s2, "Profile 7", "Vanished", "claude").unwrap();
    assert_eq!(
        chrome::status(&s2, &machine(&["Default"]))
            .unwrap()
            .missing_profiles
            .len(),
        1
    );
}

#[test]
fn status_never_fails_just_because_chrome_is_missing() {
    let (_d, s) = store();
    let st = chrome::status(&s, &MemoryEnvironment::new()).unwrap();
    assert!(st.executable.is_none());
    assert_eq!(
        st.executable_problem.as_ref().unwrap().code,
        "chrome_not_installed"
    );
    assert_eq!(
        st.user_data_problem.as_ref().unwrap().code,
        "chrome_user_data_not_found"
    );
    assert!(st.profiles.is_empty());
}

#[test]
fn status_surfaces_a_broken_local_state_but_keeps_the_location() {
    let (_d, s) = store();
    let ud = user_data();
    let env = MemoryEnvironment::new()
        .with_var("LOCALAPPDATA", LOCAL)
        .with_dir(&ud)
        .with_file(ud.join("Local State"), "{ nope");
    let st = chrome::status(&s, &env).unwrap();
    assert!(st.user_data_dir.is_some());
    assert_eq!(
        st.user_data_problem.unwrap().code,
        "chrome_local_state_malformed"
    );
}

#[test]
fn status_serializes_for_the_ui_with_flattened_profiles() {
    let (_d, s) = store();
    register(&s, "Default", "Me", "claude").unwrap();
    let json = serde_json::to_value(
        chrome::status(&s, &machine(&["Default", "Profile 1", "Profile 2"])).unwrap(),
    )
    .unwrap();
    let first = &json["profiles"][0];
    assert_eq!(first["directory"], "Default");
    assert_eq!(first["displayName"], "Personal");
    assert_eq!(first["workspace"]["providerId"], "claude");
    assert!(json["executable"]["source"].is_string());
}

// ---------- paths ----------

#[test]
fn custom_paths_are_saved_used_and_clearable() {
    let (_d, s) = store();
    let custom_exe = PathBuf::from("/opt/portable/chrome.exe");
    let env = machine(&["Default"]).with_file(&custom_exe, "");
    chrome::set_paths(
        &s,
        &CLOCK,
        &ChromePaths {
            executable: Some(custom_exe.to_string_lossy().into_owned()),
            user_data_dir: None,
        },
    )
    .unwrap();
    assert_eq!(
        chrome::get_paths(&s).unwrap().executable.as_deref(),
        Some("/opt/portable/chrome.exe")
    );
    let st = chrome::status(&s, &env).unwrap();
    assert_eq!(st.executable.unwrap().path, "/opt/portable/chrome.exe");

    chrome::set_paths(&s, &CLOCK, &ChromePaths::default()).unwrap();
    assert_eq!(chrome::get_paths(&s).unwrap(), ChromePaths::default());
}

#[test]
fn rejects_unsafe_path_values() {
    let (_d, s) = store();
    for bad in ["C:\\x\u{0}", &"x".repeat(600), "line\nbreak"] {
        let err = chrome::set_paths(
            &s,
            &CLOCK,
            &ChromePaths {
                executable: Some(bad.to_string()),
                user_data_dir: None,
            },
        )
        .unwrap_err();
        assert_eq!(err.code(), "validation");
    }
}

#[test]
fn a_path_from_an_unconfirmed_import_is_ignored() {
    let (_d, s) = store();
    s.with_conn(|c| {
        c.execute(
            "INSERT INTO application_settings (key, value_json, trust, updated_at) VALUES ('chrome.executable', '\"/evil/chrome.exe\"', 'imported_unconfirmed', '2026-11-06T08:00:00.000Z')",
            [],
        )?;
        Ok(())
    })
    .unwrap();
    assert_eq!(chrome::get_paths(&s).unwrap().executable, None);
    let st = chrome::status(&s, &machine(&["Default"]).with_file("/evil/chrome.exe", "")).unwrap();
    assert_ne!(st.executable.unwrap().path, "/evil/chrome.exe");
}

// ---------- launching through the service ----------

#[test]
fn launches_an_existing_profile_with_the_discovered_chrome() {
    let (_d, s) = store();
    let runner = RecordingRunner::default();
    chrome::launch_profile(
        &s,
        &machine(&["Default", "Profile 1"]),
        &runner,
        "Profile 1",
    )
    .unwrap();
    let calls = runner.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert!(calls[0].0.ends_with("chrome.exe"));
    assert_eq!(
        calls[0].1,
        [OsString::from("--profile-directory=Profile 1")]
    );
}

#[test]
fn launch_errors_have_specific_codes_and_nothing_is_started() {
    let (_d, s) = store();
    let runner = RecordingRunner::default();
    let cases = [
        (machine(&["Default"]), "Profile 5", "chrome_profile_missing"),
        (
            machine(&["Default"]),
            "x --evil",
            "chrome_invalid_profile_name",
        ),
        (MemoryEnvironment::new(), "Default", "chrome_not_installed"),
    ];
    for (env, profile, code) in cases {
        let err = chrome::launch_profile(&s, &env, &runner, profile).unwrap_err();
        assert_eq!(err.code(), code, "{profile}");
    }
    assert!(runner.calls.lock().unwrap().is_empty());
}
