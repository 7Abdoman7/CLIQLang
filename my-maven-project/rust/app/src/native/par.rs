//! Worker threads for the state-vector kernels (PERF_PLAN.md step 2).

/// How many threads a kernel may use.
pub(super) fn threads() -> usize {
    1
}

/// Runs `body(from, to)` over `0..count`, cut into ranges.
pub(super) fn split(count: usize, _threads: usize, body: &(dyn Fn(usize, usize) + Sync)) {
    body(0, count);
}
