use serde_json::json;
use shadowdiff::shadow;

#[test]
fn tolerate_ignores_timestamp_and_id_paths() {
    let legacy = |_| json!({"id": "a1", "ts": 100, "value": 1});
    let new = |_| json!({"id": "b2", "ts": 999, "value": 1});
    let report = shadow((), legacy, new)
        .tolerate(|path| path.contains("id") || path.contains("ts"))
        .run();
    assert!(!report.has_mismatches());
    assert_eq!(report.tolerated_count(), 2);
}

#[test]
fn tolerate_keeps_unmatched_mismatches() {
    let legacy = |_| json!({"ts": 100, "value": 1});
    let new = |_| json!({"ts": 999, "value": 2});
    let report = shadow((), legacy, new)
        .tolerate(|path| path.contains("ts"))
        .run();
    assert!(report.has_mismatches());
    assert_eq!(report.mismatches().len(), 1);
    assert_eq!(report.mismatches()[0].path, ".value");
    assert_eq!(report.tolerated_count(), 1);
}

#[test]
fn replay_pattern_runs_external_once_and_feeds_both() {
    use std::cell::Cell;
    let calls = Cell::new(0);
    let external = || {
        calls.set(calls.get() + 1);
        42
    };
    let ext = external();
    assert_eq!(calls.get(), 1);
    let legacy = |(e, n): (i32, i32)| json!({"result": n + e});
    let new = |(e, n): (i32, i32)| json!({"result": n + e});
    let report = shadow((ext, 1), legacy, new).run();
    assert!(!report.has_mismatches());
    assert_eq!(report.output()["result"], json!(43));
}

#[test]
fn first_mismatch_and_render() {
    let legacy = |_| json!({"a": 1, "b": 2});
    let new = |_| json!({"a": 9, "b": 8});
    let report = shadow((), legacy, new).run();
    let first = report.first_mismatch().unwrap();
    assert_eq!(first.path, ".a");
    let text = report.render();
    assert!(text.contains("2 mismatch(es)"));
    assert!(text.contains("a: legacy=1 new=9"));
    assert!(text.contains("changed"));
}

#[test]
fn mismatches_serialize_to_json_for_machines() {
    let legacy = |_| json!({"a": 1});
    let new = |_| json!({"a": 2});
    let report = shadow((), legacy, new).run();
    let json = serde_json::to_string(report.mismatches()).unwrap();
    assert!(json.contains("\"path\":\".a\""));
    assert!(json.contains("\"kind\":\"Changed\""));
}
