use awm_core::chrome::discovery::{
    candidate_paths, default_user_data_dir, detect_executable, detect_user_data_dir,
    ExecutableSource,
};
use awm_core::chrome::env::MemoryEnvironment;
use awm_core::chrome::launch::{launch, plan_launch, RecordingRunner};
use awm_core::chrome::local_state::{parse_local_state, scan_profiles};
use awm_core::chrome::ChromeError;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

const LOCAL: &str = "/fake/AppData/Local";
const PROGRAM_FILES: &str = "/fake/Program Files";
const PROGRAM_FILES_X86: &str = "/fake/Program Files (x86)";

const LOCAL_STATE: &str = r#"{
  "profile": {
    "info_cache": {
      "Profile 2": { "name": "Work", "avatar_icon": "chrome://theme/IDR_PROFILE_AVATAR_5" },
      "Default":   { "name": "Personal", "avatar_icon": "chrome://theme/IDR_PROFILE_AVATAR_26", "user_name": "me@example.com", "gaia_name": "Me" },
      "Profile 1": { "name": "Work", "user_name": "me@work.example" }
    },
    "last_used": "Profile 1",
    "profiles_order": ["Default", "Profile 1", "Profile 2"]
  },
  "something_else": { "huge": [1, 2, 3] }
}"#;

fn app_dir(base: &str) -> PathBuf {
    PathBuf::from(base)
        .join("Google")
        .join("Chrome")
        .join("Application")
        .join("chrome.exe")
}
fn user_data() -> PathBuf {
    PathBuf::from(LOCAL)
        .join("Google")
        .join("Chrome")
        .join("User Data")
}

fn installed() -> MemoryEnvironment {
    let ud = user_data();
    MemoryEnvironment::new()
        .with_var("LOCALAPPDATA", LOCAL)
        .with_file(app_dir(LOCAL), "")
        .with_dir(&ud)
        .with_file(ud.join("Local State"), LOCAL_STATE)
        .with_dir(ud.join("Default"))
        .with_dir(ud.join("Profile 1"))
        .with_dir(ud.join("Profile 2"))
}

// ---------- executable ----------

#[test]
fn finds_chrome_in_the_per_user_location_first() {
    let exe = detect_executable(
        &installed()
            .with_var("PROGRAMFILES", PROGRAM_FILES)
            .with_file(app_dir(PROGRAM_FILES), ""),
        None,
    )
    .unwrap();
    assert_eq!(exe.source, ExecutableSource::LocalAppData);
    assert_eq!(Path::new(&exe.path), app_dir(LOCAL));
}

#[test]
fn falls_back_to_program_files_locations() {
    let env = MemoryEnvironment::new()
        .with_var("PROGRAMFILES", PROGRAM_FILES)
        .with_file(app_dir(PROGRAM_FILES), "");
    assert_eq!(
        detect_executable(&env, None).unwrap().source,
        ExecutableSource::ProgramFiles
    );

    let env = MemoryEnvironment::new()
        .with_var("PROGRAMFILES(X86)", PROGRAM_FILES_X86)
        .with_file(app_dir(PROGRAM_FILES_X86), "");
    assert_eq!(
        detect_executable(&env, None).unwrap().source,
        ExecutableSource::ProgramFilesX86
    );
}

#[test]
fn candidates_follow_the_environment_not_hardcoded_paths() {
    assert!(candidate_paths(&MemoryEnvironment::new()).is_empty());
    let env = MemoryEnvironment::new().with_var("LOCALAPPDATA", "/custom/local");
    let c = candidate_paths(&env);
    assert_eq!(c.len(), 1);
    assert!(c[0].0.starts_with("/custom/local"));
}

#[test]
fn reports_where_it_looked_when_chrome_is_missing() {
    let env = MemoryEnvironment::new()
        .with_var("LOCALAPPDATA", LOCAL)
        .with_var("PROGRAMFILES", PROGRAM_FILES);
    let err = detect_executable(&env, None).unwrap_err();
    match &err {
        ChromeError::NotInstalled { searched } => {
            assert!(searched.contains("chrome.exe") && searched.contains("Program Files"))
        }
        other => panic!("unexpected {other:?}"),
    }
    assert_eq!(err.code(), "chrome_not_installed");
    let nothing = detect_executable(&MemoryEnvironment::new(), None).unwrap_err();
    assert!(nothing.to_string().contains("no standard install location"));
}

#[test]
fn a_custom_executable_wins_and_is_never_silently_replaced() {
    let custom = PathBuf::from("/opt/portable/chrome.exe");
    let env = installed().with_file(&custom, "");
    let exe = detect_executable(&env, Some(&custom)).unwrap();
    assert_eq!(exe.source, ExecutableSource::Custom);

    // missing file: error, even though a standard install exists
    let err = detect_executable(&installed(), Some(&custom)).unwrap_err();
    assert!(matches!(err, ChromeError::CustomExecutableInvalid(_)));
}

#[test]
fn a_custom_executable_must_look_like_chrome() {
    for bad in [
        "/tmp/calc.exe",
        "/tmp/chrome.exe.bak",
        "/tmp/powershell.exe",
        "/",
    ] {
        let p = PathBuf::from(bad);
        let env = MemoryEnvironment::new().with_file(&p, "");
        assert!(
            matches!(
                detect_executable(&env, Some(&p)),
                Err(ChromeError::CustomExecutableInvalid(_))
            ),
            "{bad}"
        );
    }
    let upper = PathBuf::from("/x/CHROME.EXE");
    assert!(detect_executable(
        &MemoryEnvironment::new().with_file(&upper, ""),
        Some(&upper)
    )
    .is_ok());
}

// ---------- user data directory ----------

#[test]
fn locates_the_default_user_data_directory_and_local_state() {
    let ud = detect_user_data_dir(&installed(), None).unwrap();
    assert!(!ud.is_custom);
    assert_eq!(Path::new(&ud.path), user_data());
    assert_eq!(Path::new(&ud.local_state), user_data().join("Local State"));
    assert_eq!(default_user_data_dir(&MemoryEnvironment::new()), None);
}

#[test]
fn supports_a_custom_user_data_directory() {
    let custom = PathBuf::from("/data/chrome-profiles");
    let env = MemoryEnvironment::new()
        .with_dir(&custom)
        .with_file(custom.join("Local State"), "{}");
    let ud = detect_user_data_dir(&env, Some(&custom)).unwrap();
    assert!(ud.is_custom);
}

#[test]
fn explains_each_way_the_user_data_directory_can_be_unusable() {
    assert_eq!(
        detect_user_data_dir(&MemoryEnvironment::new(), None),
        Err(ChromeError::UserDataDirNotFound)
    );

    let env = MemoryEnvironment::new().with_var("LOCALAPPDATA", LOCAL);
    assert!(matches!(
        detect_user_data_dir(&env, None),
        Err(ChromeError::UserDataDirMissing(_))
    ));

    let env = env.with_dir(user_data());
    assert!(matches!(
        detect_user_data_dir(&env, None),
        Err(ChromeError::LocalStateMissing(_))
    ));
}

// ---------- Local State parsing ----------

fn all_exist(_: &str) -> bool {
    true
}

#[test]
fn parses_profiles_in_chromes_order_with_metadata() {
    let scan = parse_local_state(LOCAL_STATE, all_exist).unwrap();
    let dirs: Vec<_> = scan.profiles.iter().map(|p| p.directory.as_str()).collect();
    assert_eq!(dirs, ["Default", "Profile 1", "Profile 2"]);
    let default = &scan.profiles[0];
    assert_eq!(default.display_name, "Personal");
    assert_eq!(default.user_name.as_deref(), Some("me@example.com"));
    assert_eq!(default.avatar_index, Some(26));
    assert!(scan.profiles[1].is_last_used && !default.is_last_used);
    assert!(scan.warnings.is_empty());
}

#[test]
fn flags_profiles_that_share_a_display_name() {
    let scan = parse_local_state(LOCAL_STATE, all_exist).unwrap();
    let flags: Vec<_> = scan
        .profiles
        .iter()
        .map(|p| p.duplicate_display_name)
        .collect();
    assert_eq!(
        flags,
        [false, true, true],
        "both 'Work' profiles must be distinguishable by directory"
    );
}

#[test]
fn falls_back_to_natural_order_without_profiles_order() {
    let json = r#"{"profile":{"info_cache":{"Profile 10":{},"Profile 2":{},"Default":{}}}}"#;
    let dirs: Vec<_> = parse_local_state(json, all_exist)
        .unwrap()
        .profiles
        .into_iter()
        .map(|p| p.directory)
        .collect();
    assert_eq!(dirs, ["Default", "Profile 2", "Profile 10"]);
}

#[test]
fn uses_the_directory_when_a_profile_has_no_usable_name() {
    let json = r#"{"profile":{"info_cache":{"Default":{"name":""},"Profile 1":{"name":5},"Profile 2":{"name":"bad\u0007name"}}}}"#;
    let names: Vec<_> = parse_local_state(json, all_exist)
        .unwrap()
        .profiles
        .into_iter()
        .map(|p| p.display_name)
        .collect();
    assert_eq!(names, ["Default", "Profile 1", "Profile 2"]);
}

#[test]
fn ignores_directory_names_that_are_not_real_profile_directories() {
    let json = r#"{"profile":{"info_cache":{
        "Default":{"name":"ok"},
        "../../evil":{"name":"x"},
        "Profile 1; calc":{"name":"x"},
        "Guest Profile":{"name":"guest"},
        "System Profile":{"name":"sys"}
    }}}"#;
    let scan = parse_local_state(json, all_exist).unwrap();
    assert_eq!(scan.profiles.len(), 1);
    assert_eq!(scan.warnings.len(), 4);
    assert!(
        scan.warnings.iter().all(|w| !w.contains("evil")),
        "untrusted names are not echoed back"
    );
}

#[test]
fn survives_unexpected_shapes_without_panicking() {
    for json in [
        r#"{}"#,
        r#"{"profile":null}"#,
        r#"{"profile":{"info_cache":[]}}"#,
        r#"{"profile":{"info_cache":{"Default":null,"Profile 1":[1,2],"Profile 2":"x"}}}"#,
        r#"{"profile":{"info_cache":{"Default":{"avatar_icon":12345,"user_name":{"a":1}}},"profiles_order":"nope","last_used":5}}"#,
    ] {
        let scan = parse_local_state(json, all_exist).unwrap_or_else(|e| panic!("{json}: {e}"));
        assert!(scan.profiles.len() <= 3);
    }
}

#[test]
fn rejects_malformed_json() {
    for bad in ["", "not json", "{\"profile\":", "\u{feff}{"] {
        assert_eq!(
            parse_local_state(bad, all_exist),
            Err(ChromeError::LocalStateMalformed),
            "{bad:?}"
        );
    }
}

#[test]
fn truncates_overlong_text_and_drops_control_characters() {
    let long = "x".repeat(500);
    let json = format!(r#"{{"profile":{{"info_cache":{{"Default":{{"name":"{long}"}}}}}}}}"#);
    let p = &parse_local_state(&json, all_exist).unwrap().profiles[0];
    assert_eq!(p.display_name.chars().count(), 200);
}

#[test]
fn detects_profiles_whose_directory_was_deleted() {
    let env = installed();
    let ud = detect_user_data_dir(&env, None).unwrap();
    let scan = scan_profiles(&env, &ud).unwrap();
    assert!(scan.profiles.iter().all(|p| p.exists_on_disk));

    let ud_path = user_data();
    let env = MemoryEnvironment::new()
        .with_var("LOCALAPPDATA", LOCAL)
        .with_dir(&ud_path)
        .with_file(ud_path.join("Local State"), LOCAL_STATE)
        .with_dir(ud_path.join("Default"));
    let scan = scan_profiles(&env, &detect_user_data_dir(&env, None).unwrap()).unwrap();
    let exists: Vec<_> = scan.profiles.iter().map(|p| p.exists_on_disk).collect();
    assert_eq!(exists, [true, false, false]);
}

#[test]
fn reports_an_unreadable_local_state() {
    let ud_path = user_data();
    let env = MemoryEnvironment::new()
        .with_var("LOCALAPPDATA", LOCAL)
        .with_dir(&ud_path)
        .with_unreadable_file(ud_path.join("Local State"));
    let ud = detect_user_data_dir(&env, None).unwrap();
    assert!(matches!(
        scan_profiles(&env, &ud),
        Err(ChromeError::LocalStateUnreadable(_))
    ));
}

// ---------- launching ----------

#[test]
fn builds_the_exact_invocation_for_an_existing_profile() {
    let env = installed();
    let exe = detect_executable(&env, None).unwrap();
    let ud = detect_user_data_dir(&env, None).unwrap();
    let plan = plan_launch(&env, &exe, &ud, "Profile 1").unwrap();
    assert_eq!(plan.program, app_dir(LOCAL));
    assert_eq!(
        plan.args,
        [OsString::from("--profile-directory=Profile 1")],
        "default data dir is left alone"
    );
}

#[test]
fn passes_the_user_data_directory_only_when_it_is_custom() {
    let custom = PathBuf::from("/data/chrome-profiles");
    let env = installed()
        .with_dir(&custom)
        .with_file(custom.join("Local State"), "{}")
        .with_dir(custom.join("Default"));
    let exe = detect_executable(&env, None).unwrap();
    let ud = detect_user_data_dir(&env, Some(&custom)).unwrap();
    let plan = plan_launch(&env, &exe, &ud, "Default").unwrap();
    assert_eq!(plan.args.len(), 2);
    assert_eq!(
        plan.args[1],
        OsString::from(format!("--user-data-dir={}", custom.display()))
    );
}

#[test]
fn never_launches_a_profile_that_does_not_exist_on_disk() {
    let env = installed();
    let exe = detect_executable(&env, None).unwrap();
    let ud = detect_user_data_dir(&env, None).unwrap();
    assert_eq!(
        plan_launch(&env, &exe, &ud, "Profile 9"),
        Err(ChromeError::ProfileMissing("Profile 9".into()))
    );
}

#[test]
fn refuses_profile_names_that_could_inject_arguments() {
    let env = installed();
    let exe = detect_executable(&env, None).unwrap();
    let ud = detect_user_data_dir(&env, None).unwrap();
    for bad in [
        "Default --remote-debugging-port=9222",
        "../Default",
        "Profile 1\" --x",
        "",
        "--user-data-dir=/tmp",
    ] {
        assert_eq!(
            plan_launch(&env, &exe, &ud, bad),
            Err(ChromeError::InvalidProfileName),
            "{bad:?}"
        );
    }
}

#[test]
fn spawns_with_separate_arguments_and_maps_failures() {
    let env = installed();
    let exe = detect_executable(&env, None).unwrap();
    let ud = detect_user_data_dir(&env, None).unwrap();
    let plan = plan_launch(&env, &exe, &ud, "Profile 2").unwrap();

    let runner = RecordingRunner::default();
    launch(&runner, &plan).unwrap();
    let calls = runner.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].1,
        [OsString::from("--profile-directory=Profile 2")],
        "one argv element, no shell quoting involved"
    );
    drop(calls);

    let missing = RecordingRunner {
        fail_with: Some(std::io::ErrorKind::NotFound),
        ..Default::default()
    };
    let err = launch(&missing, &plan).unwrap_err();
    assert!(matches!(&err, ChromeError::LaunchFailed(m) if m.contains("not found")));
    assert_eq!(err.code(), "chrome_launch_failed");
}
