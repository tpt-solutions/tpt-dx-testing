use tpt_test_log_macro::tpt_test;

#[tpt_test]
fn sync_test_passes() {
    tracing::info!("this log is captured");
    assert_eq!(1 + 1, 2);
}

#[tpt_test]
async fn async_test_passes() {
    tracing::info!("async log captured");
    assert_eq!(2 + 2, 4);
}

#[tpt_test]
fn sync_test_with_multiple_logs() {
    tracing::debug!("debug message");
    tracing::info!("info message");
    tracing::warn!("warn message");
    assert_eq!(1 + 1, 2);
}

#[tpt_test]
async fn async_test_with_logs() {
    tracing::info!("async step 1");
    tracing::info!("async step 2");
    assert_eq!(3 * 3, 9);
}
