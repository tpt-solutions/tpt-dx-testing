#![allow(non_camel_case_types, dead_code)]

use tpt_async_mock::automock;

#[automock]
trait Greeter {
    fn greet(&self, name: &str) -> String;
    fn add(&self, a: i32, b: i32) -> i32;
}

#[test]
fn mock_greet() {
    let mock = MockGreeter::new();
    mock.expect_greet()
        .returning(|name| format!("Hello, {}!", name));

    assert_eq!(mock.greet("World"), "Hello, World!");
    assert_eq!(mock.greet("Alice"), "Hello, Alice!");
}

#[test]
fn mock_add() {
    let mock = MockGreeter::new();
    mock.expect_add().returning(|a, b| a + b);

    assert_eq!(mock.add(2, 3), 5);
    assert_eq!(mock.add(-1, 1), 0);
}

#[test]
#[should_panic(expected = "No expectation set")]
fn mock_no_expectation_panics() {
    let mock = MockGreeter::new();
    mock.greet("test");
}

#[automock]
trait MultiMethod {
    fn alpha(&self) -> i32;
    fn beta(&self, x: i32) -> i32;
    fn gamma(&self, a: i32, b: i32, c: i32) -> i32;
}

#[test]
fn mock_multiple_methods() {
    let mock = MockMultiMethod::new();
    mock.expect_alpha().returning(|| 42);
    mock.expect_beta().returning(|x| x * 2);
    mock.expect_gamma().returning(|a, b, c| a + b + c);

    assert_eq!(mock.alpha(), 42);
    assert_eq!(mock.beta(5), 10);
    assert_eq!(mock.gamma(1, 2, 3), 6);
}

#[automock]
trait DefaultReturn {
    fn get_value(&self) -> i32;
}

#[test]
fn mock_default_trait() {
    let default_mock = <MockDefaultReturn as Default>::default();
    default_mock.expect_get_value().returning(|| 0);
    assert_eq!(default_mock.get_value(), 0);
}

#[automock]
trait AsyncService {
    async fn fetch(&self, url: &str) -> String;
}

#[tokio::test]
async fn mock_async_fetch() {
    let mock = MockAsyncService::new();
    mock.expect_fetch().returning(|url| {
        let url = url.to_string();
        Box::pin(async move { format!("response from {}", url) })
    });

    let result = mock.fetch("http://example.com").await;
    assert_eq!(result, "response from http://example.com");
}

fn assert_send<T: Send>() {}

#[test]
fn mock_is_send() {
    assert_send::<MockGreeter>();
    assert_send::<MockAsyncService>();
}

#[tokio::test]
async fn mock_send_in_spawn() {
    let mock = MockAsyncService::new();
    mock.expect_fetch().returning(|url| {
        let url = url.to_string();
        Box::pin(async move { format!("fetched {}", url) })
    });

    let handle = tokio::spawn(async move { mock.fetch("http://test.com").await });

    let result = handle.await.unwrap();
    assert_eq!(result, "fetched http://test.com");
}

#[automock]
trait WithReference {
    fn process(&self, data: &str) -> String;
}

#[automock]
trait WithOptional {
    fn find(&self, id: i32) -> Option<String>;
}

#[automock]
trait WithResult {
    fn parse(&self, input: &str) -> Result<i32, String>;
}

#[test]
fn mock_with_reference() {
    let mock = MockWithReference::new();
    mock.expect_process().returning(|data| data.to_uppercase());
    assert_eq!(mock.process("hello"), "HELLO");
}

#[test]
fn mock_with_optional() {
    let mock = MockWithOptional::new();
    mock.expect_find().returning(|id| {
        if id > 0 {
            Some(format!("item_{}", id))
        } else {
            None
        }
    });
    assert_eq!(mock.find(42), Some("item_42".into()));
    assert_eq!(mock.find(-1), None);
}

#[test]
fn mock_with_result() {
    let mock = MockWithResult::new();
    mock.expect_parse()
        .returning(|input| input.parse::<i32>().map_err(|e| e.to_string()));
    assert_eq!(mock.parse("42"), Ok(42));
    assert!(mock.parse("abc").is_err());
}

#[automock]
trait Transformer {
    fn transform(&self, a: i32, b: i32, c: &str) -> String;
}

#[test]
fn mock_transformer() {
    let mock = MockTransformer::new();
    mock.expect_transform()
        .returning(|a, b, c| format!("{}-{}-{}", a, b, c));
    assert_eq!(mock.transform(1, 2, "three"), "1-2-three");
}
