// SPDX-License-Identifier: GPL-3.0-or-later
//! Bink worker lifecycle, independent of compressed-packet playback.
//! Native-name experimental subset; no decoder or custom affinity contract.
use crate::imports::{ImportRegistry, ServiceStatus};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};

const DLL: &str = "Bink2Scarlett.dll";
const MAX_WORKERS: usize = 16;
struct Worker {
    stop: Option<mpsc::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}
impl Worker {
    fn request_stop(&mut self) {
        if let Some(tx) = self.stop.take() {
            let _ = tx.send(());
        }
    }
    fn join(&mut self) -> bool {
        self.request_stop();
        self.thread.take().is_none_or(|t| t.join().is_ok())
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.join();
    }
}
#[derive(Default)]
struct Pool {
    workers: BTreeMap<u32, Worker>,
}
impl Pool {
    fn start(&mut self, id: u32, param: u64) -> bool {
        if param != 0
            || id > i32::MAX as u32
            || self.workers.len() >= MAX_WORKERS
            || self.workers.contains_key(&id)
        {
            return false;
        }
        let (tx, rx) = mpsc::channel();
        let Ok(thread) = thread::Builder::new()
            .name(format!("xenora-bink-{id}"))
            .spawn(move || {
                let _ = rx.recv();
            })
        else {
            return false;
        };
        self.workers.insert(
            id,
            Worker {
                stop: Some(tx),
                thread: Some(thread),
            },
        );
        true
    }
    fn request(&mut self, id: u32) -> bool {
        let Some(w) = self.workers.get_mut(&id) else {
            return false;
        };
        w.request_stop();
        true
    }
    fn wait(&mut self, id: u32) -> bool {
        if self.workers.get(&id).is_none_or(|w| w.stop.is_some()) {
            return false;
        }
        self.workers.remove(&id).is_some_and(|mut w| w.join())
    }
    fn clear(&mut self) {
        for w in self.workers.values_mut() {
            w.request_stop();
        }
        self.workers.clear();
    }
}
impl Drop for Pool {
    fn drop(&mut self) {
        self.clear();
    }
}

pub(super) fn register(registry: &mut ImportRegistry) {
    let pool = Arc::new(Mutex::new(Pool::default()));
    let p = Arc::clone(&pool);
    registry.register_with_status(
        DLL,
        "BinkStartAsyncThread",
        ServiceStatus::Partial,
        move |a, _, _| {
            Ok(u64::from(
                p.lock().expect("Bink workers").start(a.rcx as u32, a.rdx),
            ))
        },
    );
    let p = Arc::clone(&pool);
    registry.register_with_status(
        DLL,
        "BinkRequestStopAsyncThread",
        ServiceStatus::Partial,
        move |a, _, _| {
            Ok(u64::from(
                p.lock().expect("Bink workers").request(a.rcx as u32),
            ))
        },
    );
    let p = Arc::clone(&pool);
    registry.register_with_status(
        DLL,
        "BinkWaitStopAsyncThread",
        ServiceStatus::Partial,
        move |a, _, _| {
            Ok(u64::from(
                p.lock().expect("Bink workers").wait(a.rcx as u32),
            ))
        },
    );
    registry.register_with_status(
        DLL,
        "BinkFreeGlobals",
        ServiceStatus::Partial,
        move |_, _, _| {
            pool.lock().expect("Bink workers").clear();
            Ok(0)
        },
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wave35_worker_lifecycle() {
        let mut p = Pool::default();
        assert!(p.start(1, 0));
        assert!(!p.start(1, 0));
        assert!(!p.wait(1));
        assert!(p.request(1));
        assert!(p.wait(1));
        assert!(!p.wait(1));
        assert!(p.start(1, 0));
    }
    #[test]
    fn wave35_bounds() {
        let mut p = Pool::default();
        assert!(!p.start(u32::MAX, 0));
        assert!(!p.start(1, 1));
        for id in 0..MAX_WORKERS as u32 {
            assert!(p.start(id, 0));
        }
        assert!(!p.start(MAX_WORKERS as u32, 0));
        p.clear();
        assert!(p.workers.is_empty());
    }
    #[test]
    fn wave35_reset() {
        let mut p = Pool::default();
        assert!(p.start(0, 0));
        assert!(p.start(2, 0));
        p.clear();
        p.clear();
        assert!(!p.request(2));
        assert!(p.start(2, 0));
    }
}
