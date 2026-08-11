//! # ring.rs
//!
//! A fixed-size ring buffer used by the keyboard and mouse drivers to queue
//! events without ever allocating memory (the IRQs may fire at any time).

use core::mem::MaybeUninit;

/// A fixed-size ring buffer. `push` drops the oldest value when full.
pub struct RingBuffer<T: Copy, const N: usize> {
    data: [MaybeUninit<T>; N],
    head: usize,
    len: usize,
}

impl<T: Copy, const N: usize> RingBuffer<T, N> {
    /// Creates a new empty ring buffer.
    pub const fn new() -> Self {
        RingBuffer {
            data: [MaybeUninit::uninit(); N],
            head: 0,
            len: 0,
        }
    }

    /// Appends a value, dropping the oldest value if the buffer is full.
    pub fn push(&mut self, value: T) {
        let idx = (self.head + self.len) % N;
        self.data[idx] = MaybeUninit::new(value);
        if self.len < N {
            self.len += 1;
        } else {
            self.head = (self.head + 1) % N;
        }
    }

    /// Removes and returns the oldest value, or `None` if empty.
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        let value = unsafe { self.data[self.head].assume_init() };
        self.head = (self.head + 1) % N;
        self.len -= 1;
        Some(value)
    }

    /// Returns `true` if the buffer is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Empties the buffer.
    pub fn clear(&mut self) {
        self.head = 0;
        self.len = 0;
    }
}