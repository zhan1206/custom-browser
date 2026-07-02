// ============================================================
// Rasterization module - Thread pool for parallel tile rasterization
// ============================================================

use std::sync::{Arc, Mutex};
use std::thread;

/// Rasterization worker thread pool
pub struct RasterThreadPool {
    workers: Vec<thread::JoinHandle<()>>,
    active_jobs: Arc<Mutex<usize>>,
    max_threads: usize,
}

impl RasterThreadPool {
    pub fn new(max_threads: usize) -> Self {
        RasterThreadPool {
            workers: Vec::new(),
            active_jobs: Arc::new(Mutex::new(0)),
            max_threads,
        }
    }

    /// Submit a batch of rasterization jobs
    pub fn rasterize_batch<F>(&mut self, jobs: Vec<F>)
    where
        F: FnOnce() + Send + 'static,
    {
        // Distribute jobs across threads
        let chunk_size = (jobs.len() + self.max_threads - 1) / self.max_threads;
        let jobs = Arc::new(Mutex::new(jobs));

        for _ in 0..self.max_threads.min(chunk_size)) {
            let jobs_clone = Arc::clone(&jobs);
            let active = Arc::clone(&self.active_jobs);

            let handle = thread::spawn(move || {
                loop {
                    let job = {
                        let mut jobs_lock = jobs_clone.lock().unwrap();
                        jobs_lock.pop()
                    };

                    match job {
                        Some(f) => {
                            *active.lock().unwrap() += 1;
                            f();
                            *active.lock().unwrap() -= 1;
                        }
                        None => break,
                    }
                }
            });

            self.workers.push(handle);
        }
    }

    /// Wait for all jobs to complete
    pub fn wait_all(&mut self) {
        while let Some(handle) = self.workers.pop() {
            let _ = handle.join();
        }
    }

    /// Get number of currently active jobs
    pub fn active_count(&self) -> usize {
        *self.active_jobs.lock().unwrap()
    }
}

impl Drop for RasterThreadPool {
    fn drop(&mut self) {
        self.wait_all();
    }
}
