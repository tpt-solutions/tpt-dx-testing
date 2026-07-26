#![allow(dead_code)]

use tpt_snapshot_derive::Snapshot;

#[derive(Snapshot)]
struct User {
    id: u64,
    name: String,
}

#[derive(Snapshot)]
struct UserWithRedact {
    id: u64,
    name: String,
    #[snapshot(redact)]
    email: String,
}

#[derive(Snapshot)]
struct UserWithSkip {
    id: u64,
    name: String,
    #[snapshot(skip)]
    created_at: String,
}

#[derive(Snapshot)]
enum Status {
    Active,
    Inactive,
    Banned { reason: String },
}

#[derive(Snapshot)]
struct Point(i32, i32);

#[derive(Snapshot)]
struct UnitStruct;

#[derive(Snapshot)]
struct Generic<T: std::fmt::Debug> {
    id: u64,
    value: T,
}

#[test]
fn basic_struct_snapshot() {
    let user = User {
        id: 42,
        name: "Alice".into(),
    };
    let snap = user.to_snapshot_string();
    assert!(snap.contains("User {"));
    assert!(snap.contains("id: 42"));
    assert!(snap.contains("name: \"Alice\""));
}

#[test]
fn redacted_field() {
    let user = UserWithRedact {
        id: 1,
        name: "Bob".into(),
        email: "bob@example.com".into(),
    };
    let snap = user.to_snapshot_string();
    assert!(snap.contains("name: \"Bob\""));
    assert!(snap.contains("email: [REDACTED]"));
    assert!(!snap.contains("bob@example.com"));
}

#[test]
fn skipped_field() {
    let user = UserWithSkip {
        id: 1,
        name: "Bob".into(),
        created_at: "2025-01-01".into(),
    };
    let snap = user.to_snapshot_string();
    assert!(snap.contains("id: 1"));
    assert!(snap.contains("name: \"Bob\""));
    assert!(!snap.contains("created_at"));
}

#[test]
fn enum_variants() {
    let active = Status::Active;
    let snap = active.to_snapshot_string();
    assert!(snap.contains("Active"));

    let banned = Status::Banned {
        reason: "spam".into(),
    };
    let snap = banned.to_snapshot_string();
    assert!(snap.contains("Banned {"));
    assert!(snap.contains("reason: \"spam\""));
}

#[test]
fn tuple_struct() {
    let p = Point(3, 4);
    let snap = p.to_snapshot_string();
    assert!(snap.contains("Point ("));
    assert!(snap.contains("0: 3"));
    assert!(snap.contains("1: 4"));
}

#[test]
fn unit_struct() {
    let u = UnitStruct;
    let snap = u.to_snapshot_string();
    assert_eq!(snap, "UnitStruct");
}

#[test]
fn generic_struct() {
    let item = Generic {
        id: 1,
        value: "hello".to_string(),
    };
    let snap = item.to_snapshot_string();
    assert!(snap.contains("Generic {"));
    assert!(snap.contains("id: 1"));
    assert!(snap.contains("value: \"hello\""));
}

#[test]
fn generic_struct_with_number() {
    let item = Generic {
        id: 2,
        value: 42i32,
    };
    let snap = item.to_snapshot_string();
    assert!(snap.contains("value: 42"));
}
