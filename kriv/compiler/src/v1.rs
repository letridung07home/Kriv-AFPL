//! Runtime switch between the frozen v0 compiler and the v1 compiler.
//!
//! Both binaries (`kriv` and `kriv-v1`) are built from this crate. The default
//! binary runs with v1 mode off; `kriv-v1` sets it on before any parsing.

use std::sync::atomic::{AtomicBool, Ordering};

static V1: AtomicBool = AtomicBool::new(false);

pub fn set_enabled(on: bool) {
    V1.store(on, Ordering::SeqCst);
}

pub fn enabled() -> bool {
    V1.load(Ordering::SeqCst)
}
