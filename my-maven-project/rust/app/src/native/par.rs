//! Worker threads for the state-vector kernels (PERF_PLAN.md step 2, ADR-058).
//!
//! One rayon pool for the whole process, sized by `CLIQ_THREADS` (the same variable VQE
//! reads) or else by the number of logical CPUs. Kernels split their work only from 2^17
//! amplitudes up (`kernels::PAR_FROM`); below that, waking the pool costs more than it saves.
//! Every amplitude is computed by the same arithmetic whichever thread runs it, so results do
//! not depend on the thread count.

use std::sync::OnceLock;

fn pool() -> &'static Option<rayon::ThreadPool> {
    static POOL: OnceLock<Option<rayon::ThreadPool>> = OnceLock::new();
    POOL.get_or_init(|| {
        let n = configured();
        if n <= 1 {
            return None;
        }
        rayon::ThreadPoolBuilder::new()
            .num_threads(n)
            .thread_name(|i| format!("cliq-sim-{i}"))
            .build()
            .ok()
    })
}

fn configured() -> usize {
    std::env::var("CLIQ_THREADS")
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|&v| v > 0)
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, std::num::NonZero::get))
}

/// How many threads a kernel may use (1 when there is no pool).
pub(super) fn threads() -> usize {
    pool()
        .as_ref()
        .map_or(1, rayon::ThreadPool::current_num_threads)
}

/// Runs `body(from, to)` over `0..count`, cut into ranges spread over the pool.
pub(super) fn split(count: usize, threads: usize, body: &(dyn Fn(usize, usize) + Sync)) {
    let Some(pool) = pool() else {
        body(0, count);
        return;
    };
    if threads <= 1 || count <= 1 {
        body(0, count);
        return;
    }
    // a few ranges per thread, so a slow core (or an E-core) does not hold the rest up
    let ranges = (threads * 4).min(count);
    let size = count.div_ceil(ranges);
    pool.scope(|s| {
        for r in 0..ranges {
            let (from, to) = (r * size, ((r + 1) * size).min(count));
            if from < to {
                s.spawn(move |_| body(from, to));
            }
        }
    });
}

/// `f(0..count)` in order, on the pool when `parallel` (and there is one).
pub(super) fn map<T: Send>(
    count: usize,
    parallel: bool,
    f: &(dyn Fn(usize) -> T + Sync),
) -> Vec<T> {
    use rayon::prelude::*;
    match pool() {
        Some(pool) if parallel && count > 1 => {
            pool.install(|| (0..count).into_par_iter().map(f).collect())
        }
        _ => (0..count).map(f).collect(),
    }
}
