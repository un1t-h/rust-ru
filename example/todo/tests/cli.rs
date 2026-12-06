use std::path::PathBuf;
use todo::{Priority, add, complete, load, pending, save};

fn tmp_path(name: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("todo-test-{name}-{}.json", std::process::id()));
    let _ = std::fs::remove_file(&p);
    p
}

#[test]
fn roundtrip_through_file() {
    let path = tmp_path("roundtrip");
    let mut tasks = Vec::new();
    add(&mut tasks, "первая", Priority::High).unwrap();
    add(&mut tasks, "вторая", Priority::Low).unwrap();
    save(&path, &tasks).unwrap();

    let loaded = load(&path).unwrap();
    assert_eq!(loaded.len(), 2);
    assert_eq!(loaded[0].title, "первая");
    assert_eq!(loaded[0].priority, Priority::High);

    let _ = std::fs::remove_file(&path);
}

#[test]
fn load_missing_file_is_empty() {
    let path = tmp_path("missing");
    let tasks = load(&path).unwrap();
    assert!(tasks.is_empty());
}

#[test]
fn complete_then_pending_excludes() {
    let mut tasks = Vec::new();
    add(&mut tasks, "a", Priority::High).unwrap();
    add(&mut tasks, "b", Priority::Low).unwrap();
    complete(&mut tasks, 1).unwrap();
    let p = pending(&tasks);
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].title, "b");
}
