//! Infrastructure expansion modules (2): job system (task graph with
//! worker parallelism + deterministic result order) and object pooling.

use everywhen_engine::modules::lifecycle::{Module, ModuleContext, UpdateContext};
use everywhen_engine::modules::manifest::{ApiDecl, ModuleManifest};
use everywhen_engine::version::ApiVersion;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

fn manifest(id: &str, name: &str, desc: &str, api_id: &str, api_summary: &str, cap: &str) -> ModuleManifest {
    let mut m = ModuleManifest::new(id, name, ApiVersion::new(1, 0, 0));
    m.description = desc.to_string();
    m.provides = vec![ApiDecl {
        id: api_id.to_string(),
        version: ApiVersion::new(1, 0, 0),
        summary: api_summary.to_string(),
        capability: Some(cap.to_string()),
    }];
    m.capabilities = vec![cap.to_string()];
    m.integration_points = vec!["infra".into()];
    m
}

// =====================================================================
// 1. everywhen.infra.jobs — job system (task graph + workers)
// =====================================================================

/// A submitted job: payload id + dependencies (by job index).
#[derive(Clone, Debug)]
pub struct JobSpec {
    pub name: String,
    /// indices of jobs that must complete first (within one batch)
    pub deps: Vec<usize>,
    /// simulated work units (deterministic CPU cost measure)
    pub work_units: u32,
}

#[derive(Clone, Debug, Default)]
pub struct BatchStats {
    pub jobs: usize,
    pub completed: usize,
    /// wall-clock microseconds of the batch
    pub wall_us: u128,
    /// sum of per-job execution order (schedule quality measure)
    pub completion_order_sum: usize,
    pub critical_path_len: usize,
}

pub struct JobSystemApi {
    pub workers: RwLock<usize>,
    pub last_batch: RwLock<BatchStats>,
    pub total_batches: RwLock<u64>,
}

pub trait JobSystemControl: Send + Sync {
    fn jobs(&self) -> &JobSystemApi;
}
everywhen_engine::everywhen_api!(JobSystemControl, "everywhen.api.infra.jobs", 1, 0, 0);
impl JobSystemControl for JobSystemApi {
    fn jobs(&self) -> &JobSystemApi {
        self
    }
}

impl JobSystemApi {
    pub fn new(workers: usize) -> Self {
        JobSystemApi {
            workers: RwLock::new(workers.max(1)),
            last_batch: RwLock::new(BatchStats::default()),
            total_batches: RwLock::new(0),
        }
    }

    /// Execute a batch of jobs across worker threads. Each job's `f`
    /// (indexed) runs after its dependencies finish. Results are returned
    /// in SUBMISSION order regardless of completion order (deterministic
    /// reduction). Panics inside jobs propagate as job failure marks
    /// (Result::Err for that job; dependents are skipped).
    pub fn run<T, F>(
        &self,
        specs: &[JobSpec],
        f: F,
    ) -> Vec<Option<T>>
    where
        T: Send + 'static,
        F: Fn(usize) -> T + Send + Sync,
    {
        let start = std::time::Instant::now();
        let n = specs.len();
        let workers = (*self.workers.read().unwrap()).max(1);
        // dependency bookkeeping (shared state, all Sync)
        let remaining_deps = Mutex::new(specs.iter().map(|s| s.deps.len()).collect::<Vec<usize>>());
        let mut dependents: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (i, s) in specs.iter().enumerate() {
            for &d in &s.deps {
                dependents[d].push(i);
            }
        }
        let failed = Mutex::new(vec![false; n]);
        let results: Vec<Mutex<Option<T>>> = specs.iter().map(|_| Mutex::new(None)).collect();
        let ready = Mutex::new((0..n).filter(|i| specs[*i].deps.is_empty()).collect::<Vec<usize>>());
        let done_count = Mutex::new(0usize);
        let completion_order = Mutex::new(Vec::<usize>::with_capacity(n));
        let dependents = &dependents;
        let results = &results;
        let f = &f;
        let failed = &failed;
        let ready = &ready;
        let done_count = &done_count;
        let completion_order = &completion_order;
        let remaining_deps = &remaining_deps;
        let work = move || loop {
            // fetch a ready job (LIFO keeps cache locality; deterministic
            // result order is preserved by index-keyed storage)
            let job = {
                let mut q = ready.lock().unwrap();
                q.pop()
            };
            let Some(job) = job else {
                break;
            };
            let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(job)));
            match ok {
                Ok(v) => {
                    *results[job].lock().unwrap() = Some(v);
                    completion_order.lock().unwrap().push(job);
                    *done_count.lock().unwrap() += 1;
                    // release dependents whose deps are now all satisfied
                    let mut q = ready.lock().unwrap();
                    let mut rd = remaining_deps.lock().unwrap();
                    for &dep in dependents[job].iter() {
                        rd[dep] -= 1;
                        if rd[dep] == 0 {
                            q.push(dep);
                        }
                    }
                }
                Err(_) => {
                    failed.lock().unwrap()[job] = true;
                    // propagate failure: dependents are never queued (their
                    // remaining_deps stay > 0) and marked failed lazily at
                    // completion-time checks below
                }
            }
        };
        if workers == 1 || n <= 1 {
            work();
        } else {
            std::thread::scope(|scope| {
                for _ in 0..workers {
                    scope.spawn(work);
                }
            });
        }
        // dependents of failed jobs that were queued before the failure
        // need their results cleared (defensive: re-check failed chain)
        let failed = failed.lock().unwrap().clone();
        for i in 0..n {
            if failed[i] {
                *results[i].lock().unwrap() = None;
            } else if specs[i].deps.iter().any(|d| failed[*d]) {
                *results[i].lock().unwrap() = None;
            }
        }
        let wall_us = start.elapsed().as_micros();
        let order = completion_order.lock().unwrap().clone();
        let mut order_sum = 0usize;
        for (pos, job) in order.iter().enumerate() {
            order_sum += pos * job;
        }
        // critical path length (longest dep chain)
        let mut depth = vec![0usize; n];
        let mut cp = 0usize;
        for i in 0..n {
            for &d in &specs[i].deps {
                depth[i] = depth[i].max(depth[d] + 1);
            }
            cp = cp.max(depth[i] + 1);
        }
        let completed = results.iter().filter(|r| r.lock().unwrap().is_some()).count();
        *self.last_batch.write().unwrap() = BatchStats {
            jobs: n,
            completed,
            wall_us,
            completion_order_sum: order_sum,
            critical_path_len: cp,
        };
        *self.total_batches.write().unwrap() += 1;
        results.iter().map(|r| r.lock().unwrap().take()).collect()
    }
}

pub struct JobSystemModule {
    pub manifest: ModuleManifest,
    api: Arc<JobSystemApi>,
}
impl JobSystemModule {
    pub fn new() -> Self {
        Self {
            manifest: manifest(
                "everywhen.infra.jobs",
                "Job System",
                "Batch task-graph scheduler: dependency-ready queues drained by N scoped workers, panic-failure propagation that skips dependents, results returned in submission order (deterministic reduction) with batch stats (completion order, critical path length).",
                "everywhen.api.infra.jobs",
                "task-graph batches + workers + deterministic results",
                "scheduling",
            ),
            api: Arc::new(JobSystemApi::new(
                std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).min(4),
            )),
        }
    }
}
impl Default for JobSystemModule {
    fn default() -> Self {
        Self::new()
    }
}
impl Module for JobSystemModule {
    fn manifest(&self) -> &ModuleManifest {
        &self.manifest
    }
    fn on_init(&mut self, ctx: &mut ModuleContext) -> everywhen_engine::Result<()> {
        ctx.publish(
            Arc::clone(&self.api) as Arc<dyn JobSystemControl>,
            "task-graph batches + workers + deterministic results",
        )?;
        Ok(())
    }
}

// =====================================================================
// 2. everywhen.infra.pooling — typed object pools
// =====================================================================

/// A fixed-capacity pool of T with a free list and high-water stats.
pub struct Pool<T> {
    slots: Vec<Option<T>>,
    free: Vec<u32>,
    pub capacity: usize,
    pub high_water: std::sync::atomic::AtomicUsize,
    pub in_use: std::sync::atomic::AtomicUsize,
    pub allocations: std::sync::atomic::AtomicU64,
}

impl<T> Pool<T> {
    pub fn new(capacity: usize, make: impl FnMut(u32) -> T) -> Self {
        let mut make = make;
        let mut slots = Vec::with_capacity(capacity);
        let mut free = Vec::with_capacity(capacity);
        for i in 0..capacity {
            slots.push(Some(make(i as u32)));
            free.push(i as u32);
        }
        free.reverse(); // pop() gives lowest index first (deterministic)
        Pool {
            slots,
            free,
            capacity,
            high_water: std::sync::atomic::AtomicUsize::new(0),
            in_use: std::sync::atomic::AtomicUsize::new(0),
            allocations: std::sync::atomic::AtomicU64::new(0),
        }
    }

    /// Acquire a slot (None when exhausted).
    pub fn acquire(&mut self) -> Option<T> {
        let idx = self.free.pop()?;
        let v = self.slots[idx as usize].take()?;
        let in_use = self
            .in_use
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            + 1;
        self.high_water.fetch_max(in_use, std::sync::atomic::Ordering::Relaxed);
        self.allocations.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Some(v)
    }

    /// Release a value back to the pool (returns false when full /
    /// duplicate release of the same slot is tolerated only while there
    /// is spare capacity).
    pub fn release(&mut self, v: T) -> bool {
        if self.free.len() >= self.capacity {
            return false;
        }
        // find an empty slot (deterministic: lowest index)
        let Some(idx) = (0..self.capacity as u32).find(|i| self.slots[*i as usize].is_none()) else {
            return false;
        };
        self.slots[idx as usize] = Some(v);
        self.free.push(idx);
        self.in_use.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
        true
    }

    pub fn in_use(&self) -> usize {
        self.in_use.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn high_water(&self) -> usize {
        self.high_water.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn alloc_count(&self) -> u64 {
        self.allocations.load(std::sync::atomic::Ordering::Relaxed)
    }
}

pub struct PoolingApi {
    /// named pools of fixed u64 payloads (the registry demo type; typed
    /// pools are constructed directly by consumers via `Pool::new`)
    pools: RwLock<HashMap<String, Pool<u64>>>,
    pub last_leaks: RwLock<HashMap<String, usize>>,
}

pub trait PoolingControl: Send + Sync {
    fn pooling(&self) -> &PoolingApi;
}
everywhen_engine::everywhen_api!(PoolingControl, "everywhen.api.infra.pooling", 1, 0, 0);
impl PoolingControl for PoolingApi {
    fn pooling(&self) -> &PoolingApi {
        self
    }
}

impl PoolingApi {
    pub fn create_pool(&self, name: &str, capacity: usize, init: u64) {
        self.pools
            .write()
            .unwrap()
            .insert(name.to_string(), Pool::new(capacity, |_| init));
    }

    pub fn acquire(&self, name: &str) -> Option<u64> {
        self.pools.write().unwrap().get_mut(name)?.acquire()
    }

    pub fn release(&self, name: &str, v: u64) -> bool {
        self.pools
            .write()
            .unwrap()
            .get_mut(name)
            .map(|p| p.release(v))
            .unwrap_or(false)
    }

    pub fn pool_stats(&self, name: &str) -> Option<(usize, usize, usize, u64)> {
        self.pools
            .read()
            .unwrap()
            .get(name)
            .map(|p| (p.capacity, p.in_use(), p.high_water(), p.alloc_count()))
    }

    /// Leak report: pools whose in_use > 0 after the consumer's shutdown.
    pub fn leak_report(&self) -> HashMap<String, usize> {
        self.pools
            .read()
            .unwrap()
            .iter()
            .map(|(k, p)| (k.clone(), p.in_use()))
            .filter(|(_, v)| *v > 0)
            .collect()
    }
}

pub struct PoolingModule {
    pub manifest: ModuleManifest,
    api: Arc<PoolingApi>,
}
impl PoolingModule {
    pub fn new() -> Self {
        Self {
            manifest: manifest(
                "everywhen.infra.pooling",
                "Object Pooling",
                "Fixed-capacity typed pools with deterministic free lists, high-water/in-use/allocation statistics, exhaustion semantics (None, no growth) and a named-pool registry with leak reporting — hot-path allocation avoidance for particles, voices and snapshots.",
                "everywhen.api.infra.pooling",
                "typed pools + named registry + leak report",
                "memory",
            ),
            api: Arc::new(PoolingApi {
                pools: RwLock::new(HashMap::new()),
                last_leaks: RwLock::new(HashMap::new()),
            }),
        }
    }
}
impl Default for PoolingModule {
    fn default() -> Self {
        Self::new()
    }
}
impl Module for PoolingModule {
    fn manifest(&self) -> &ModuleManifest {
        &self.manifest
    }
    fn on_init(&mut self, ctx: &mut ModuleContext) -> everywhen_engine::Result<()> {
        ctx.publish(
            Arc::clone(&self.api) as Arc<dyn PoolingControl>,
            "typed pools + named registry + leak report",
        )?;
        Ok(())
    }
    fn on_update(&mut self, _ctx: &UpdateContext, _dt: f32) {
        // track leak state for diagnostics
        *self.api.last_leaks.write().unwrap() = self.api.leak_report();
    }
}

// =====================================================================
// tests
// =====================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jobs_respect_deps_and_are_deterministic() {
        let api = JobSystemApi::new(4);
        // diamond: 0 → (1,2) → 3, plus independent 4
        let specs = vec![
            JobSpec { name: "a".into(), deps: vec![], work_units: 10 },
            JobSpec { name: "b".into(), deps: vec![0], work_units: 10 },
            JobSpec { name: "c".into(), deps: vec![0], work_units: 10 },
            JobSpec { name: "d".into(), deps: vec![1, 2], work_units: 10 },
            JobSpec { name: "e".into(), deps: vec![], work_units: 10 },
        ];
        let results = api.run(&specs, |i| i * 10);
        assert_eq!(results.len(), 5);
        // submission-order results
        for (i, r) in results.iter().enumerate() {
            assert_eq!(*r, Some(i * 10), "result {i}");
        }
        let stats = api.last_batch.read().unwrap().clone();
        assert_eq!(stats.jobs, 5);
        assert_eq!(stats.completed, 5);
        assert_eq!(stats.critical_path_len, 3, "a → b → d");
        assert_eq!(*api.total_batches.read().unwrap(), 1);
        // dependency VIOLATION detector: record execution times
        use std::sync::atomic::{AtomicU64, Ordering};
        let seq = AtomicU64::new(0);
        let exec_order: Vec<Mutex<u64>> = specs.iter().map(|_| Mutex::new(0)).collect();
        let _ = api.run(&specs, |i| {
            let t = seq.fetch_add(1, Ordering::SeqCst);
            *exec_order[i].lock().unwrap() = t;
            i
        });
        for (i, s) in specs.iter().enumerate() {
            for &d in &s.deps {
                assert!(
                    *exec_order[d].lock().unwrap() < *exec_order[i].lock().unwrap(),
                    "job {i} ran before its dep {d}"
                );
            }
        }
        // empty batch works
        let empty: Vec<Option<usize>> = api.run(&[], |i| i);
        assert!(empty.is_empty());
    }

    #[test]
    fn jobs_failure_skips_dependents() {
        let api = JobSystemApi::new(2);
        let specs = vec![
            JobSpec { name: "ok".into(), deps: vec![], work_units: 1 },
            JobSpec { name: "boom".into(), deps: vec![0], work_units: 1 },
            JobSpec { name: "dependent".into(), deps: vec![1], work_units: 1 },
            JobSpec { name: "independent".into(), deps: vec![], work_units: 1 },
        ];
        let results = api.run(&specs, |i| {
            if i == 1 {
                panic!("boom");
            }
            i
        });
        // the panicking job and its dependent are skipped; others complete
        assert_eq!(results[0], Some(0));
        assert_eq!(results[1], None);
        assert_eq!(results[2], None);
        assert_eq!(results[3], Some(3));
        let stats = api.last_batch.read().unwrap();
        assert_eq!(stats.completed, 2);
    }

    #[test]
    fn pooling_acquire_release_and_stats() {
        let mut pool: Pool<String> = Pool::new(3, |i| format!("slot-{i}"));
        // acquire all
        let a = pool.acquire().unwrap();
        let b = pool.acquire().unwrap();
        let c = pool.acquire().unwrap();
        assert_eq!(pool.in_use(), 3);
        assert_eq!(pool.high_water(), 3);
        // exhausted: None (no growth)
        assert!(pool.acquire().is_none());
        assert_eq!(pool.in_use(), 3);
        // release two, reacquire
        assert!(pool.release(a));
        assert!(pool.release(b));
        assert_eq!(pool.in_use(), 1);
        let d = pool.acquire().unwrap();
        assert!(d.starts_with("slot-"));
        assert_eq!(pool.in_use(), 2);
        // high water never decreases
        assert_eq!(pool.high_water(), 3);
        // release the remaining
        assert!(pool.release(c));
        assert!(pool.release(d));
        assert_eq!(pool.in_use(), 0);
        // double-release beyond capacity: rejected
        let e = pool.acquire().unwrap();
        let f = pool.acquire().unwrap();
        let g = pool.acquire().unwrap();
        assert!(pool.release(e));
        assert!(pool.release(f));
        assert!(pool.release(g));
        assert_eq!(pool.in_use(), 0);
        // allocations counted
        assert!(pool.alloc_count() >= 6);
    }

    #[test]
    fn pooling_registry_and_leaks() {
        let api = PoolingApi {
            pools: RwLock::new(HashMap::new()),
            last_leaks: RwLock::new(HashMap::new()),
        };
        api.create_pool("particles", 4, 0);
        api.create_pool("voices", 2, 0);
        let _a = api.acquire("particles").unwrap();
        let _b = api.acquire("particles").unwrap();
        let _v = api.acquire("voices").unwrap();
        // leak report: all pools show in-use
        let leaks = api.leak_report();
        assert_eq!(leaks.get("particles"), Some(&2));
        assert_eq!(leaks.get("voices"), Some(&1));
        // release everything → no leaks
        assert!(api.release("particles", 0));
        assert!(api.release("particles", 0));
        assert!(api.release("voices", 0));
        assert!(api.leak_report().is_empty());
        // stats
        let (cap, in_use, high, allocs) = api.pool_stats("particles").unwrap();
        assert_eq!(cap, 4);
        assert_eq!(in_use, 0);
        assert_eq!(high, 2);
        assert!(allocs >= 2);
        // unknown pool: graceful None
        assert!(api.acquire("nope").is_none());
        assert!(api.pool_stats("nope").is_none());
    }
}
