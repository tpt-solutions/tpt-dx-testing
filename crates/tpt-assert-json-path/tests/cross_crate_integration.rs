//! Cross-crate integration example composing tpt-assert-json-path, tpt-snapshot,
//! tpt-snapshot-derive, and tpt-async-mock in a realistic test scenario.

use serde_json::json;
use tpt_assert_json_path::assert_json;
use tpt_async_mock::automock;
use tpt_snapshot_derive::Snapshot;

// --- Domain model ---

#[derive(Snapshot, Debug, serde::Serialize)]
struct User {
    id: u64,
    name: String,
    email: String,
}

// --- Service trait + mock ---

#[automock]
trait UserService {
    fn get_user(&self, id: u64) -> Option<User>;
}

// --- Tests ---

#[test]
fn mock_returns_user_and_assert_json() {
    let mock = MockUserService::new();
    mock.expect_get_user().returning(|id| {
        Some(User {
            id,
            name: "Alice".into(),
            email: "alice@example.com".into(),
        })
    });

    let user = mock.get_user(42).expect("user should exist");

    // Convert to JSON and use assert_json! assertions
    let value = serde_json::to_value(&user).unwrap();
    assert_json!(value).path("$.id").is_equal(json!(42));
    assert_json!(value).path("$.name").is_string("Alice");
    assert_json!(value).path("$.email").contains("@example.com");
}

#[test]
fn snapshot_of_user_produces_expected_output() {
    let user = User {
        id: 1,
        name: "Bob".into(),
        email: "bob@example.com".into(),
    };

    let snap = user.to_snapshot_string();
    assert!(snap.contains("User {"));
    assert!(snap.contains("id: 1"));
    assert!(snap.contains("name: \"Bob\""));
    assert!(snap.contains("email: \"bob@example.com\""));
}

#[test]
fn mock_with_json_assertions_on_nested_response() {
    let mock = MockUserService::new();
    mock.expect_get_user().returning(|id| {
        Some(User {
            id,
            name: "Charlie".into(),
            email: "charlie@test.org".into(),
        })
    });

    let user = mock.get_user(99).unwrap();
    let value = serde_json::to_value(&user).unwrap();

    // Deep path assertion
    assert_json!(value).path("$.name").is_string("Charlie");
    assert_json!(value).path("$.id").is_number();
    assert_json!(value).path("$.email").matches(r"@\w+\.\w+");

    // Snapshot the response
    let snap = user.to_snapshot_string();
    assert!(snap.contains("id: 99"));
}

#[tokio::test]
async fn async_mock_with_json_assertions() {
    #[automock]
    trait AsyncUserService {
        async fn fetch_user(&self, id: u64) -> Option<User>;
    }

    let mock = MockAsyncUserService::new();
    mock.expect_fetch_user().returning(|id| {
        Box::pin(async move {
            Some(User {
                id,
                name: "AsyncUser".into(),
                email: "async@example.com".into(),
            })
        })
    });

    let user = mock.fetch_user(7).await.expect("user should exist");
    let value = serde_json::to_value(&user).unwrap();
    assert_json!(value).path("$.name").is_string("AsyncUser");
    assert_json!(value).path("$.id").is_equal(json!(7));
}
