use serde::Deserialize;
use tpt_fixture_loader::{load_json_file, load_yaml_file};

#[derive(Deserialize, Debug)]
struct User {
    id: u64,
    name: String,
    email: String,
}

fn main() {
    let dir = std::env::temp_dir().join("tpt_fixture_example");
    std::fs::create_dir_all(&dir).unwrap();

    let json_path = dir.join("user.json");
    std::fs::write(
        &json_path,
        r#"{"id": 1, "name": "Alice", "email": "alice@example.com"}"#,
    )
    .unwrap();

    let user: User = load_json_file(&json_path).unwrap();
    println!(
        "Loaded user from JSON: id={}, name={}, email={}",
        user.id, user.name, user.email
    );

    let yaml_path = dir.join("user.yaml");
    std::fs::write(&yaml_path, "id: 2\nname: Bob\nemail: bob@example.com").unwrap();

    let user: User = load_yaml_file(&yaml_path).unwrap();
    println!(
        "Loaded user from YAML: id={}, name={}, email={}",
        user.id, user.name, user.email
    );

    std::fs::remove_dir_all(&dir).ok();
}
