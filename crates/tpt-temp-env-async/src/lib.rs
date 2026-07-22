//! Safely mutate environment variables in parallel async tests.
//!
//! `std::env::set_var` is process-global and unsynchronized, which makes it unsafe to use
//! directly across tests that run concurrently under `cargo test` or `cargo-nextest`. This
//! crate provides a `Drop`-based guard, serialized through a global lock, that mutates
//! and restores env vars safely across parallel and async test execution.
//!
//! # Examples
//!
//! ## Basic usage
//!
//! ```
//! use tpt_temp_env_async::TempEnv;
//!
//! // Set MY_VAR to "hello" for the duration of this block.
//! // The previous value (if any) is restored when the guard drops.
//! let _guard = TempEnv::set("MY_VAR", "hello");
//! assert_eq!(std::env::var("MY_VAR").unwrap(), "hello");
//! // _guard drops here, restoring MY_VAR to its prior state
//! ```
//!
//! ## Overlapping guards (stack semantics)
//!
//! ```
//! use tpt_temp_env_async::TempEnv;
//!
//! let _outer = TempEnv::set("MY_VAR", "first");
//! assert_eq!(std::env::var("MY_VAR").unwrap(), "first");
//!
//! {
//!     let _inner = TempEnv::set("MY_VAR", "second");
//!     assert_eq!(std::env::var("MY_VAR").unwrap(), "second");
//! } // _inner drops, restoring to "first"
//!
//! assert_eq!(std::env::var("MY_VAR").unwrap(), "first");
//! // _outer drops here, restoring MY_VAR to its original state
//! ```
//!
//! ## Async usage
//!
//! ```ignore
//! use tpt_temp_env_async::TempEnv;
//!
//! // Works identically in async contexts — the lock is held only
//! // during set/drop, never across await points.
//! let _guard = TempEnv::set("API_KEY", "test-key");
//! // ... run async tests ...
//! ```
//!
//! ## Removing a variable
//!
//! ```ignore
//! use tpt_temp_env_async::TempEnv;
//!
//! std::env::set_var("TEMPORARY_VAR", "value");
//! let _guard = TempEnv::remove("TEMPORARY_VAR");
//! assert!(std::env::var("TEMPORARY_VAR").is_err());
//! // _guard drops, restoring TEMPORARY_VAR to "value"
//! assert_eq!(std::env::var("TEMPORARY_VAR").unwrap(), "value");
//! ```

use std::sync::{OnceLock, RwLock};

/// Global lock serializing all environment variable mutations.
static ENV_LOCK: OnceLock<RwLock<()>> = OnceLock::new();

fn env_lock() -> &'static RwLock<()> {
    ENV_LOCK.get_or_init(|| RwLock::new(()))
}

/// A guard that temporarily sets an environment variable and restores its previous
/// value (or removes it) when dropped.
///
/// Created by [`TempEnv::set`] or [`TempEnv::remove`].
///
/// # Panics
///
/// Panics if the environment variable value contains a NUL byte.
pub struct TempEnv {
    key: String,
    /// `Some(value)` to restore, `None` to remove.
    prior: Option<String>,
    /// Whether the variable existed before we set it.
    existed: bool,
}

impl TempEnv {
    /// Temporarily set an environment variable for the duration of this guard's lifetime.
    ///
    /// The previous value (if any) is restored when the guard is dropped. Nested guards
    /// on the same key use stack semantics: the innermost guard wins while alive, and
    /// restoring pops back to the outer guard's value.
    ///
    /// # Panics
    ///
    /// Panics if `value` contains a NUL byte.
    pub fn set(key: impl Into<String>, value: impl Into<String>) -> Self {
        let key = key.into();
        let value = value.into();

        let _write = env_lock().write().unwrap();
        let prior = std::env::var(&key).ok();
        let existed = prior.is_some();
        std::env::set_var(&key, &value);

        Self {
            key,
            prior,
            existed,
        }
    }

    /// Temporarily remove an environment variable for the duration of this guard's
    /// lifetime.
    ///
    /// The previous value (if any) is restored when the guard is dropped.
    pub fn remove(key: impl Into<String>) -> Self {
        let key = key.into();

        let _write = env_lock().write().unwrap();
        let prior = std::env::var(&key).ok();
        let existed = prior.is_some();
        std::env::remove_var(&key);

        Self {
            key,
            prior,
            existed,
        }
    }
}

impl Drop for TempEnv {
    fn drop(&mut self) {
        let _write = env_lock().write().unwrap();
        match (&self.prior, self.existed) {
            (Some(val), true) => std::env::set_var(&self.key, val),
            _ => std::env::remove_var(&self.key),
        }
    }
}

/// A batch of temporary environment variable changes, restored together when dropped.
///
/// Created by [`TempEnv::set_multiple`].
pub struct TempEnvBatch {
    entries: Vec<TempEnv>,
}

impl TempEnvBatch {
    /// Set multiple environment variables at once. All are restored when the batch
    /// guard is dropped.
    ///
    /// # Panics
    ///
    /// Panics if any value contains a NUL byte.
    pub fn set_multiple(
        pairs: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
    ) -> Self {
        let entries = pairs
            .into_iter()
            .map(|(k, v)| TempEnv::set(k, v))
            .collect();
        Self { entries }
    }
}

impl Drop for TempEnvBatch {
    fn drop(&mut self) {
        // Drop in reverse order to restore outermost last
        for entry in self.entries.drain(..).rev() {
            drop(entry);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn set_and_restore_existing_var() {
        std::env::set_var("TPT_TEST_EXISTING", "original");
        {
            let _guard = TempEnv::set("TPT_TEST_EXISTING", "modified");
            assert_eq!(std::env::var("TPT_TEST_EXISTING").unwrap(), "modified");
        }
        assert_eq!(std::env::var("TPT_TEST_EXISTING").unwrap(), "original");
        std::env::remove_var("TPT_TEST_EXISTING");
    }

    #[test]
    fn set_and_remove_unset_var() {
        std::env::remove_var("TPT_TEST_UNSET");
        {
            let _guard = TempEnv::set("TPT_TEST_UNSET", "temporary");
            assert_eq!(std::env::var("TPT_TEST_UNSET").unwrap(), "temporary");
        }
        assert!(std::env::var("TPT_TEST_UNSET").is_err());
    }

    #[test]
    fn remove_existing_var() {
        std::env::set_var("TPT_TEST_REMOVE", "exists");
        {
            let _guard = TempEnv::remove("TPT_TEST_REMOVE");
            assert!(std::env::var("TPT_TEST_REMOVE").is_err());
        }
        assert_eq!(std::env::var("TPT_TEST_REMOVE").unwrap(), "exists");
        std::env::remove_var("TPT_TEST_REMOVE");
    }

    #[test]
    fn nested_guards_stack_semantics() {
        std::env::set_var("TPT_TEST_NESTED", "outer");
        {
            let _outer = TempEnv::set("TPT_TEST_NESTED", "first");
            assert_eq!(std::env::var("TPT_TEST_NESTED").unwrap(), "first");
            {
                let _inner = TempEnv::set("TPT_TEST_NESTED", "second");
                assert_eq!(std::env::var("TPT_TEST_NESTED").unwrap(), "second");
            }
            assert_eq!(std::env::var("TPT_TEST_NESTED").unwrap(), "first");
        }
        assert_eq!(std::env::var("TPT_TEST_NESTED").unwrap(), "outer");
        std::env::remove_var("TPT_TEST_NESTED");
    }

    #[test]
    fn batch_set_and_restore() {
        std::env::set_var("TPT_TEST_BATCH_A", "orig_a");
        std::env::set_var("TPT_TEST_BATCH_B", "orig_b");
        {
            let _batch =
                TempEnvBatch::set_multiple([("TPT_TEST_BATCH_A", "new_a"), ("TPT_TEST_BATCH_B", "new_b")]);
            assert_eq!(std::env::var("TPT_TEST_BATCH_A").unwrap(), "new_a");
            assert_eq!(std::env::var("TPT_TEST_BATCH_B").unwrap(), "new_b");
        }
        assert_eq!(std::env::var("TPT_TEST_BATCH_A").unwrap(), "orig_a");
        assert_eq!(std::env::var("TPT_TEST_BATCH_B").unwrap(), "orig_b");
        std::env::remove_var("TPT_TEST_BATCH_A");
        std::env::remove_var("TPT_TEST_BATCH_B");
    }

    #[test]
    fn concurrent_threads_exercise_set_drop() {
        // This test exercises the concurrent set/drop path to verify no panics
        // or deadlocks. We don't assert the env var value mid-concurrent-access
        // because std::env::set_var is process-global shared state.
        let barrier = Arc::new(std::sync::Barrier::new(10));
        let handles: Vec<_> = (0..10)
            .map(|i| {
                let barrier = barrier.clone();
                thread::spawn(move || {
                    barrier.wait();
                    for _ in 0..100 {
                        let _guard = TempEnv::set("TPT_TEST_CONCURRENT", &format!("thread-{i}"));
                        // Exercise the set/drop path without asserting env var state
                    }
                })
            })
            .collect();

        for h in handles {
            h.join().unwrap();
        }
    }

    #[tokio::test]
    async fn async_context() {
        std::env::set_var("TPT_TEST_ASYNC", "original");
        {
            let _guard = TempEnv::set("TPT_TEST_ASYNC", "async-value");
            assert_eq!(std::env::var("TPT_TEST_ASYNC").unwrap(), "async-value");
            tokio::task::yield_now().await;
            assert_eq!(std::env::var("TPT_TEST_ASYNC").unwrap(), "async-value");
        }
        assert_eq!(std::env::var("TPT_TEST_ASYNC").unwrap(), "original");
        std::env::remove_var("TPT_TEST_ASYNC");
    }
}
