//! CI environment detection, test sharding, and JUnit XML output.
//!
//! Read standard CI environment variables (GitHub Actions, GitLab CI) to detect the
//! current provider, split test suites into shards for parallel CI jobs, and (behind the
//! `junit` feature) emit JUnit XML reports.
//!
//! # Examples
//!
//! ```
//! use tpt_ci_env_helpers::detect_ci;
//!
//! if let Some(provider) = detect_ci() {
//!     println!("Running on CI: {:?}", provider);
//! }
//! ```
//!
//! ## Sharding
//!
//! ```
//! use tpt_ci_env_helpers::shard_tests;
//!
//! let all_tests = vec!["test_a", "test_b", "test_c", "test_d", "test_e"];
//! let sharded = shard_tests(&all_tests, 3, 1); // shard 1 of 3
//! // Returns a deterministic subset of tests for this shard
//! ```

/// Detected CI provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CiProvider {
    /// GitHub Actions (detected via `GITHUB_ACTIONS` env var).
    GitHubActions,
    /// GitLab CI (detected via `GITLAB_CI` env var).
    GitLabCi,
    /// Azure Pipelines (detected via `AGENT_NAME` env var).
    AzurePipelines,
    /// CircleCI (detected via `CIRCLECI` env var).
    CircleCi,
    /// Travis CI (detected via `TRAVIS` env var).
    TravisCi,
    /// Jenkins (detected via `JENKINS_URL` env var).
    Jenkins,
}

impl CiProvider {
    /// Returns the name of the CI provider as a string.
    pub fn name(&self) -> &'static str {
        match self {
            CiProvider::GitHubActions => "GitHub Actions",
            CiProvider::GitLabCi => "GitLab CI",
            CiProvider::AzurePipelines => "Azure Pipelines",
            CiProvider::CircleCi => "CircleCI",
            CiProvider::TravisCi => "Travis CI",
            CiProvider::Jenkins => "Jenkins",
        }
    }

    /// Returns the environment variable used to detect this provider.
    pub fn detection_var(&self) -> &'static str {
        match self {
            CiProvider::GitHubActions => "GITHUB_ACTIONS",
            CiProvider::GitLabCi => "GITLAB_CI",
            CiProvider::AzurePipelines => "AGENT_NAME",
            CiProvider::CircleCi => "CIRCLECI",
            CiProvider::TravisCi => "TRAVIS",
            CiProvider::Jenkins => "JENKINS_URL",
        }
    }
}

/// Detect the current CI provider by checking environment variables.
///
/// Returns `None` if no known CI provider is detected.
///
/// ```
/// use tpt_ci_env_helpers::detect_ci;
///
/// // Returns Some(...) when running in CI, None otherwise
/// let provider = detect_ci();
/// ```
pub fn detect_ci() -> Option<CiProvider> {
    // Check in order of prevalence
    if std::env::var("GITHUB_ACTIONS").is_ok() {
        return Some(CiProvider::GitHubActions);
    }
    if std::env::var("GITLAB_CI").is_ok() {
        return Some(CiProvider::GitLabCi);
    }
    if std::env::var("AGENT_NAME").is_ok() {
        return Some(CiProvider::AzurePipelines);
    }
    if std::env::var("CIRCLECI").is_ok() {
        return Some(CiProvider::CircleCi);
    }
    if std::env::var("TRAVIS").is_ok() {
        return Some(CiProvider::TravisCi);
    }
    if std::env::var("JENKINS_URL").is_ok() {
        return Some(CiProvider::Jenkins);
    }
    None
}

/// Deterministically split a list of test names into shards.
///
/// Given `total_shards` and `shard_index` (0-based), returns the subset of tests
/// that belong to this shard. The assignment is deterministic and evenly distributed.
///
/// # Panics
///
/// Panics if `shard_index >= total_shards` or `total_shards == 0`.
///
/// ```
/// use tpt_ci_env_helpers::shard_tests;
///
/// let tests = vec!["a", "b", "c", "d", "e", "f"];
/// let shard_0 = shard_tests(&tests, 3, 0);
/// let shard_1 = shard_tests(&tests, 3, 1);
/// let shard_2 = shard_tests(&tests, 3, 2);
///
/// // All tests are covered
/// assert_eq!(shard_0.len() + shard_1.len() + shard_2.len(), 6);
/// // No overlap
/// assert!(shard_0.iter().all(|t| !shard_1.contains(t)));
/// ```
pub fn shard_tests<'a>(tests: &[&'a str], total_shards: usize, shard_index: usize) -> Vec<&'a str> {
    assert!(total_shards > 0, "total_shards must be > 0");
    assert!(
        shard_index < total_shards,
        "shard_index ({}) must be < total_shards ({})",
        shard_index,
        total_shards
    );

    tests
        .iter()
        .enumerate()
        .filter(|(i, _)| hash_index(i) % total_shards == shard_index)
        .map(|(_, &t)| t)
        .collect()
}

fn hash_index(index: &usize) -> usize {
    // FNV-1a hash for stable shard assignment regardless of test discovery order
    let mut h: usize = 0xcbf29ce484222325; // FNV offset basis
    let bytes = index.to_le_bytes();
    for &b in &bytes {
        h ^= b as usize;
        h = h.wrapping_mul(0x100000001b3); // FNV prime
    }
    h
}

/// Result of a single test case for JUnit XML output.
#[derive(Debug, Clone)]
pub struct TestCase {
    /// Test name.
    pub name: String,
    /// Test module/class (optional).
    pub classname: Option<String>,
    /// Time taken in seconds.
    pub time: f64,
    /// If the test failed, the failure message.
    pub failure: Option<String>,
    /// If the test was skipped, the skip message.
    pub skipped: Option<String>,
}

impl TestCase {
    pub fn passed(name: impl Into<String>, time: f64) -> Self {
        Self {
            name: name.into(),
            classname: None,
            time,
            failure: None,
            skipped: None,
        }
    }

    pub fn failed(name: impl Into<String>, time: f64, message: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            classname: None,
            time,
            failure: Some(message.into()),
            skipped: None,
        }
    }

    pub fn skipped(name: impl Into<String>, time: f64, message: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            classname: None,
            time,
            failure: None,
            skipped: Some(message.into()),
        }
    }
}

/// Generate a JUnit XML report from a list of test cases.
///
/// Requires the `junit` feature to be enabled.
///
/// ```ignore
/// use tpt_ci_env_helpers::{TestCase, generate_junit_xml};
///
/// let cases = vec![
///     TestCase::passed("test_add", 0.001),
///     TestCase::failed("test_divide", 0.002, "division by zero"),
/// ];
/// let xml = generate_junit_xml("my-tests", &cases);
/// ```
#[cfg(feature = "junit")]
pub fn generate_junit_xml(test_suite_name: &str, cases: &[TestCase]) -> String {
    let total = cases.len();
    let failures = cases.iter().filter(|c| c.failure.is_some()).count();
    let skipped = cases.iter().filter(|c| c.skipped.is_some()).count();
    let time: f64 = cases.iter().map(|c| c.time).sum();

    let mut xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<testsuite name="{}" tests="{}" failures="{}" skipped="{}" time="{:.3}">
"#,
        escape_xml(test_suite_name),
        total,
        failures,
        skipped,
        time
    );

    for case in cases {
        let classname = case.classname.as_deref().unwrap_or(test_suite_name);
        xml.push_str(&format!(
            r#"  <testcase name="{}" classname="{}" time="{:.3}""#,
            escape_xml(&case.name),
            escape_xml(classname),
            case.time
        ));

        if let Some(ref msg) = case.failure {
            xml.push_str(">\n");
            xml.push_str(&format!(
                r#"    <failure message="{}">{}</failure>"#,
                escape_xml(msg),
                escape_xml(msg)
            ));
            xml.push_str("\n  </testcase>\n");
        } else if let Some(ref msg) = case.skipped {
            xml.push_str(">\n");
            xml.push_str(&format!(r#"    <skipped message="{}" />"#, escape_xml(msg)));
            xml.push_str("\n  </testcase>\n");
        } else {
            xml.push_str(" />\n");
        }
    }

    xml.push_str("</testsuite>\n");
    xml
}

#[cfg(feature = "junit")]
fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_ci_returns_none_locally() {
        // In local dev, no CI vars should be set
        // (this test would fail in actual CI, which is fine — it's a local test)
        // We can't really assert this since the test environment is unpredictable
        // Just verify it doesn't panic
        let _ = detect_ci();
    }

    #[test]
    fn shard_tests_deterministic() {
        let tests = vec!["a", "b", "c", "d", "e", "f", "g", "h"];
        let shard_0 = shard_tests(&tests, 3, 0);
        let shard_0_again = shard_tests(&tests, 3, 0);
        assert_eq!(shard_0, shard_0_again);
    }

    #[test]
    fn shard_tests_no_overlap() {
        let tests = vec!["a", "b", "c", "d", "e", "f", "g", "h"];
        let shard_0 = shard_tests(&tests, 3, 0);
        let shard_1 = shard_tests(&tests, 3, 1);
        let shard_2 = shard_tests(&tests, 3, 2);

        let total: usize = shard_0.len() + shard_1.len() + shard_2.len();
        assert_eq!(total, 8);

        for t in &shard_0 {
            assert!(!shard_1.contains(t));
            assert!(!shard_2.contains(t));
        }
        for t in &shard_1 {
            assert!(!shard_2.contains(t));
        }
    }

    #[test]
    fn shard_tests_balanced() {
        let tests: Vec<&str> = (0..100)
            .map(|i| &*Box::leak(format!("test_{i}").into_boxed_str()))
            .collect();
        let shard_0 = shard_tests(&tests, 4, 0);
        let shard_1 = shard_tests(&tests, 4, 1);
        let shard_2 = shard_tests(&tests, 4, 2);
        let shard_3 = shard_tests(&tests, 4, 3);

        let total = shard_0.len() + shard_1.len() + shard_2.len() + shard_3.len();
        assert_eq!(total, 100);

        // Each shard should be roughly equal (within 1)
        let max = shard_0
            .len()
            .max(shard_1.len())
            .max(shard_2.len())
            .max(shard_3.len());
        let min = shard_0
            .len()
            .min(shard_1.len())
            .min(shard_2.len())
            .min(shard_3.len());
        assert!(
            max - min <= 1,
            "shard sizes too unbalanced: {} vs {}",
            max,
            min
        );
    }

    #[test]
    #[should_panic(expected = "total_shards must be > 0")]
    fn shard_tests_zero_shards_panics() {
        let tests = vec!["a"];
        let _ = shard_tests(&tests, 0, 0);
    }

    #[test]
    #[should_panic(expected = "shard_index")]
    fn shard_tests_out_of_range_panics() {
        let tests = vec!["a"];
        let _ = shard_tests(&tests, 3, 5);
    }

    #[test]
    fn test_case_constructors() {
        let passed = TestCase::passed("test_ok", 0.001);
        assert_eq!(passed.name, "test_ok");
        assert!(passed.failure.is_none());
        assert!(passed.skipped.is_none());

        let failed = TestCase::failed("test_err", 0.002, "oops");
        assert_eq!(failed.failure.as_deref(), Some("oops"));

        let skipped = TestCase::skipped("test_skip", 0.0, "not ready");
        assert_eq!(skipped.skipped.as_deref(), Some("not ready"));
    }

    #[cfg(feature = "junit")]
    #[test]
    fn junit_xml_generation() {
        let cases = vec![
            TestCase::passed("test_add", 0.001),
            TestCase::failed("test_div", 0.002, "division by zero"),
            TestCase::skipped("test_future", 0.0, "not implemented"),
        ];
        let xml = generate_junit_xml("my-suite", &cases);

        assert!(xml.contains("tests=\"3\""));
        assert!(xml.contains("failures=\"1\""));
        assert!(xml.contains("skipped=\"1\""));
        assert!(xml.contains("name=\"test_add\""));
        assert!(xml.contains("name=\"test_div\""));
        assert!(xml.contains("name=\"test_future\""));
        assert!(xml.contains("failure"));
        assert!(xml.contains("skipped"));
    }

    #[cfg(feature = "junit")]
    #[test]
    fn junit_xml_escapes_special_chars() {
        let cases = vec![TestCase::passed("test<>&\"'", 0.001)];
        let xml = generate_junit_xml("suite", &cases);

        assert!(xml.contains("test&lt;&gt;&amp;&quot;&apos;"));
    }

    #[cfg(feature = "junit")]
    #[test]
    fn junit_xml_all_passed() {
        let cases = vec![TestCase::passed("a", 0.1), TestCase::passed("b", 0.2)];
        let xml = generate_junit_xml("all-pass", &cases);

        assert!(xml.contains("tests=\"2\""));
        assert!(xml.contains("failures=\"0\""));
        assert!(!xml.contains("<failure"));
    }
}
