use serde::Serialize;
use serde_json::json;
use shadowdiff::{shadow, SideEffects};

#[derive(Serialize)]
struct User {
    name: String,
    age: u32,
}

fn legacy_user() -> impl FnOnce(&str) -> User {
    |name| User {
        name: name.to_uppercase(),
        age: 30,
    }
}

#[test]
fn identical_outputs_have_no_mismatches() {
    let report = shadow("ana", legacy_user(), legacy_user()).run();
    assert!(!report.has_mismatches());
    assert!(report.fingerprints().is_empty());
    assert_eq!(report.output().name, "ANA");
}

#[test]
fn planted_bug_is_detected_with_path() {
    let new_fn = |name: &str| User {
        name: name.to_uppercase(),
        age: 31,
    };
    let report = shadow("ana", legacy_user(), new_fn).run();
    assert!(report.has_mismatches());
    let fps = report.fingerprints();
    assert_eq!(fps.len(), 1);
    assert_eq!(fps[0].path, ".age");
    assert_eq!(fps[0].kind, shadowdiff::DiffKind::Changed);
}

#[test]
fn output_is_always_legacy_even_on_mismatch() {
    let new_fn = |_name: &str| User {
        name: "BUG".to_string(),
        age: 99,
    };
    let report = shadow("ana", legacy_user(), new_fn).run();
    assert!(report.has_mismatches());
    assert_eq!(report.output().name, "ANA");
    assert_eq!(report.output().age, 30);
}

#[test]
fn added_and_removed_keys_are_classified() {
    let legacy = |_| json!({"a": 1, "b": 2});
    let new = |_| json!({"a": 1, "c": 3});
    let report = shadow((), legacy, new).run();
    let mut kinds: Vec<_> = report
        .mismatches()
        .iter()
        .map(|m| (m.path.as_str(), m.kind))
        .collect();
    kinds.sort_by(|x, y| x.0.cmp(y.0));
    assert_eq!(
        kinds,
        vec![
            (".b", shadowdiff::DiffKind::Removed),
            (".c", shadowdiff::DiffKind::Added),
        ]
    );
}

#[test]
fn fingerprints_group_repeated_bugs() {
    let legacy = |n: i32| json!({"value": n * 2});
    let new = |n: i32| json!({"value": n * 3});
    let report = shadow(5, legacy, new).run();
    assert!(report.has_mismatches());
    assert_eq!(report.fingerprints().len(), 1);
}

#[test]
fn dry_run_sets_warning() {
    let report = shadow(1, |x| x + 1, |x| x + 1)
        .side_effects(SideEffects::DryRun)
        .run();
    assert!(report.dry_run_warning().is_some());
    let report = shadow(1, |x| x + 1, |x| x + 1).run();
    assert!(report.dry_run_warning().is_none());
}
