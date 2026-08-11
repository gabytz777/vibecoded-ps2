//! # vibecoded-ps2
//!
//! Standalone PS/2 keyboard and mouse drivers, matching the classic 8042
//! controller found on every PC and emulated by QEMU by default.
//!
//! - [`keyboard`] uses *scancode set 1* and produces a `KeyEvent` per key
//!   press: printable characters become a `char`, special keys (Enter,
//!   Backspace, arrows, Ctrl shortcuts, ...) become a `KeyKind`.
//! - [`mouse`] reassembles the standard 3-byte stream packets into
//!   `MouseEvent { dx, dy, left, right }` relative movement events.
//!
//! Both drivers are **interrupt-driven** and **allocation-free**: the
//! interrupt handlers (`keyboard::interrupt`, `mouse::interrupt`) only touch
//! statically sized ring buffers, so they stay safe in IRQ context. The host
//! polls the buffers with `try_read_key` / `try_read_event`.
//!
//! This crate was extracted from the `vibecodedos` kernel and is available
//! standalone so other kernels can reuse the drivers as-is.

#![no_std]

extern crate alloc;

use spin::Mutex;

pub mod keyboard;
pub mod mouse;
pub mod ring;

/// Platform hooks the host kernel must install with [`attach`] before calling
/// the drivers. Both fields are optional in behavior: until [`attach`] is
/// called, logging is silent and the idle fallback halts the CPU.
#[derive(Clone, Copy)]
pub struct Hooks {
    /// Log a diagnostic line (e.g. COM1 serial output).
    pub log: fn(&str),
    /// Called while the blocking [`keyboard::read_key`] waits for input. The
    /// host can tick its cursor, run a scheduler, etc.; the default fallback
    /// halts the CPU (`hlt`), which is always safe.
    pub idle: fn(),
}

impl Hooks {
    /// Hooks that log nothing and simply halt the CPU while waiting —
    /// enough to use the drivers without any host integration.
    pub const fn none() -> Self {
        Hooks {
            log: |_| {},
            idle: x86_64::instructions::hlt,
        }
    }
}

static HOOKS: Mutex<Option<Hooks>> = Mutex::new(None);

/// Installs the platform hooks. Call once, before any driver functions.
pub fn attach(hooks: Hooks) {
    *HOOKS.lock() = Some(hooks);
}

fn hooks() -> Option<Hooks> {
    *HOOKS.lock()
}

/// Mirrors the kernel's `serial_println!`: formats and forwards to the hook.
macro_rules! log {
    ($($arg:tt)*) => {
        if let Some(h) = crate::hooks() {
            (h.log)(&alloc::format!($($arg)*));
        }
    };
}

pub(crate) use log;

/// The idle callback used by blocking waits, as provided by the host (or the
/// CPU halt fallback).
pub(crate) fn idle() {
    if let Some(h) = hooks() {
        (h.idle)();
    } else {
        x86_64::instructions::hlt();
    }
}