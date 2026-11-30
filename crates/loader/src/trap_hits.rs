//! Trap hit tracking: log each stub once, count repeats, and optionally
//! append first hits (in call order) to the file named by XENORA_TRAP_LOG.

use std::collections::HashMap;
use std::io::Write;
use std::sync::{Mutex, OnceLock};

use crate::trap_stubs::{trap_stub_by_id, trap_stub_describe};

fn counts() -> &'static Mutex<HashMap<u32, u64>> {
    static COUNTS: OnceLock<Mutex<HashMap<u32, u64>>> = OnceLock::new();
    COUNTS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Record one call of trap stub `id` from guest return address `ret_va`.
pub fn trap_stub_record_hit(id: u32, ret_va: u64) {
    let n = {
        let mut map = counts().lock().expect("trap hit counts");
        let c = map.entry(id).or_insert(0);
        *c += 1;
        *c
    };

    if n == 1 {
        eprintln!("[trap] {}", trap_stub_describe(id, ret_va));
        if let Some(path) = std::env::var_os("XENORA_TRAP_LOG")
            && let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
        {
            let name = trap_stub_by_id(id)
                .map(|s| format!("{}!{}", s.module, s.symbol))
                .unwrap_or_default();
            let _ = writeln!(f, "{id}\t{name}\t0x{ret_va:016x}");
        }
    } else if n % 100_000 == 0 {
        eprintln!("[trap] stub #{id} hit {n} times (last from 0x{ret_va:016x})");
    }
}
