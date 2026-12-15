// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
use qubit_atomic::Atomic;
use qubit_executor::service::ExecutorServiceLifecycle;

/// Loads a stored executor-service lifecycle value.
///
/// # Parameters
///
/// * `lifecycle` - Atomic byte containing the service lifecycle encoding.
///
/// # Returns
///
/// The decoded lifecycle, with unknown values clamped to termination.
#[inline]
pub(crate) fn load(lifecycle: &Atomic<u8>) -> ExecutorServiceLifecycle {
    from_u8(lifecycle.load())
}

/// Transitions a running service to graceful shutdown.
///
/// # Parameters
///
/// * `lifecycle` - Atomic lifecycle value to transition when still running.
pub(crate) fn shutdown(lifecycle: &Atomic<u8>) {
    let _ = lifecycle.try_fetch_update(|current| {
        (from_u8(current) == ExecutorServiceLifecycle::Running).then_some(ExecutorServiceLifecycle::ShuttingDown as u8)
    });
}

/// Transitions a service to abrupt stop.
///
/// # Parameters
///
/// * `lifecycle` - Atomic lifecycle value to overwrite with stopping.
pub(crate) fn stop(lifecycle: &Atomic<u8>) {
    lifecycle.store(ExecutorServiceLifecycle::Stopping as u8);
}

/// Decodes a lifecycle byte, clamping invalid values to termination.
///
/// # Parameters
///
/// * `value` - Persisted lifecycle byte.
///
/// # Returns
///
/// The lifecycle represented by `value`, or terminated for larger values.
#[inline]
fn from_u8(value: u8) -> ExecutorServiceLifecycle {
    const STATES: [ExecutorServiceLifecycle; 4] = [
        ExecutorServiceLifecycle::Running,
        ExecutorServiceLifecycle::ShuttingDown,
        ExecutorServiceLifecycle::Stopping,
        ExecutorServiceLifecycle::Terminated,
    ];
    STATES[usize::from(value.min(ExecutorServiceLifecycle::Terminated as u8))]
}
