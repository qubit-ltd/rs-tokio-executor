// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Tests for [`TokioExecutor`](qubit_tokio_executor::TokioExecutor).

use std::io;
use std::sync::Mutex;
use std::sync::mpsc;
use std::time::Duration;

use qubit_executor::CancelResult;
use qubit_executor::Executor;
use qubit_executor::TaskExecutionError;
use qubit_tokio_executor::TokioExecutor;

#[tokio::test]
async fn test_tokio_executor_execute_returns_future_result() {
    let executor = TokioExecutor::new(tokio::runtime::Handle::current());

    executor
        .execute(|| Ok::<(), io::Error>(()))
        .expect("tokio executor should accept runnable")
        .await
        .expect("tokio executor should run runnable successfully");
}

#[tokio::test]
async fn test_tokio_executor_call_returns_future_value() {
    let executor = TokioExecutor::new(tokio::runtime::Handle::current());

    let value = executor
        .call(|| Ok::<usize, io::Error>(42))
        .expect("tokio executor should accept callable")
        .await
        .expect("tokio executor should return callable value");

    assert_eq!(value, 42);
}

#[test]
fn test_tokio_executor_call_uses_explicit_runtime_handle() {
    let runtime = tokio::runtime::Runtime::new().expect("runtime should build");
    let executor = TokioExecutor::new(runtime.handle().clone());
    let result = executor
        .call(|| Ok::<usize, io::Error>(42))
        .expect("submission should succeed");
    assert_eq!(result.get().expect("task should succeed"), 42);
}

#[tokio::test]
async fn test_tokio_executor_tracked_task_is_done_reports_completion() {
    let executor = TokioExecutor::new(tokio::runtime::Handle::current());
    let (started_tx, started_rx) = tokio::sync::oneshot::channel();
    let started_tx = Mutex::new(Some(started_tx));
    let (release_tx, release_rx) = mpsc::channel();
    let release_rx = Mutex::new(release_rx);

    let task = executor
        .call(move || {
            let _ = started_tx
                .lock()
                .expect("started sender mutex should not be poisoned")
                .take()
                .expect("started sender should be available")
                .send(());
            // Dropping release_tx also unblocks the closure if an assertion
            // fails.
            let _ = release_rx
                .lock()
                .expect("release receiver mutex should not be poisoned")
                .recv();
            Ok::<usize, io::Error>(42)
        })
        .expect("tokio executor should accept callable");

    tokio::time::timeout(Duration::from_secs(5), started_rx)
        .await
        .expect("blocking task should start promptly")
        .expect("blocking task should signal that it started");
    assert!(!task.is_done());
    release_tx
        .send(())
        .expect("blocking task should receive release signal");
    let result = tokio::time::timeout(Duration::from_secs(5), task)
        .await
        .expect("blocking task should finish promptly")
        .expect("tokio executor task should complete");
    assert_eq!(result, 42);
}

#[test]
fn test_tokio_executor_cancel_queued_blocking_task_reports_cancelled() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .max_blocking_threads(1)
        .enable_all()
        .build()
        .expect("tokio runtime should be created");

    runtime.block_on(async {
        let (started_tx, started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let blocker = tokio::task::spawn_blocking(move || {
            started_tx.send(()).expect("test should receive blocking start signal");
            release_rx.recv().expect("blocking task should receive release signal");
        });
        started_rx
            .recv_timeout(Duration::from_secs(1))
            .expect("blocking slot should be occupied");

        let executor = TokioExecutor::new(tokio::runtime::Handle::current());
        let task = executor
            .call(|| Ok::<(), io::Error>(()))
            .expect("tokio executor should accept callable");

        assert_eq!(task.cancel(), CancelResult::Cancelled);
        release_tx
            .send(())
            .expect("blocking task should receive release signal");
        blocker.await.expect("blocking slot task should finish");

        let result = tokio::time::timeout(Duration::from_secs(1), task)
            .await
            .expect("cancelled task should complete promptly")
            .expect_err("cancelled task should report cancellation");
        assert!(matches!(result, TaskExecutionError::Cancelled));
    });
}

#[tokio::test]
async fn test_tokio_executor_reports_task_panic() {
    let executor = TokioExecutor::new(tokio::runtime::Handle::current());

    let result = executor
        .call(|| -> Result<(), io::Error> { panic!("tokio executor panic") })
        .expect("tokio executor should accept callable")
        .await
        .expect_err("panic should be converted into task execution error");
    assert!(matches!(result, TaskExecutionError::Panicked));
}
