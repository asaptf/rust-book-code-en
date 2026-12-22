//! A safe wrapper over the C library seatbits (the header is `csrc/seatbits.h`).
//!
//! All of the package's `unsafe` is in this file, and every block has a `SAFETY` comment.
//! From outside, only the safe type [`Hall`] is visible.

use std::ffi::CStr;
use std::ptr::NonNull;
use std::sync::{Mutex, MutexGuard};

/// Raw declarations of the functions in `csrc/seatbits.h`. The module is private: a call
/// that went around [`Hall`] would bypass the `LIBRARY` lock.
mod ffi {
    use std::ffi::c_char;
    use std::ffi::c_int;

    /// An opaque hall from C.
    #[repr(C)]
    pub struct sb_hall {
        _private: [u8; 0],
    }

    unsafe extern "C" {
        pub fn sb_new(rows: u32, cols: u32) -> *mut sb_hall;
        pub fn sb_free(hall: *mut sb_hall);
        pub fn sb_take(hall: *mut sb_hall, row: u32, col: u32) -> c_int;
        pub fn sb_free_seats(hall: *const sb_hall, out: *mut u32, cap: usize) -> usize;
        pub fn sb_last_error() -> *const c_char;
    }
}

/// A library error: the text from `sb_last_error`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatError(pub String);

impl std::fmt::Display for SeatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SeatError {}

/// The result of `take`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taken {
    /// The seat was taken by this call.
    Now,
    /// The seat had already been taken.
    Already,
}

/// A hall. Owns a hall from C and frees it when dropped.
///
/// A hall can be handed to another thread (`Send`), but one hall can't be used from two
/// threads at once (there is no `Sync`):
///
/// ```compile_fail
/// let hall = seatbits::Hall::new(2, 2).unwrap();
/// std::thread::scope(|s| {
///     s.spawn(|| hall.free_seats());
///     s.spawn(|| hall.free_seats());
/// });
/// ```
pub struct Hall {
    raw: NonNull<ffi::sb_hall>,
}

// SAFETY: a hall from C isn't tied to a thread, it can be freed and used in another one.
// LIBRARY rules out a race on the shared error buffer: every call to the library is made
// under this lock. We don't implement Sync: nobody needs &Hall from two threads at once.
unsafe impl Send for Hall {}

/// The library is not thread-safe: `sb_last_error` is one buffer for the whole program.
/// Every call to the library, together with reading the error, is made under this lock.
static LIBRARY: Mutex<()> = Mutex::new(());

fn library() -> MutexGuard<'static, ()> {
    // Mutex<()> holds no data, so poisoning after a panic does no harm.
    LIBRARY.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Hall {
    /// Creates a `rows × cols` hall; an error if a dimension is outside 1..=1000.
    pub fn new(rows: u32, cols: u32) -> Result<Hall, SeatError> {
        let lock = library();
        // SAFETY: sb_new accepts any values and reports an error by returning NULL.
        let raw = unsafe { ffi::sb_new(rows, cols) };
        match NonNull::new(raw) {
            Some(raw) => Ok(Hall { raw }),
            None => Err(last_error(&lock)),
        }
    }

    /// Takes a seat; an error if there is no such seat.
    pub fn take(&mut self, row: u32, col: u32) -> Result<Taken, SeatError> {
        let lock = library();
        // SAFETY: self.raw came from sb_new and hasn't been freed yet (only Drop frees it),
        // and &mut self guarantees that nothing else is accessing the hall right now.
        match unsafe { ffi::sb_take(self.raw.as_ptr(), row, col) } {
            0 => Ok(Taken::Now),
            1 => Ok(Taken::Already),
            _ => Err(last_error(&lock)),
        }
    }

    /// Codes of the free seats (`row * 1000 + seat`) in ascending order.
    pub fn free_seats(&self) -> Vec<u32> {
        let _lock = library();
        // SAFETY: with cap = 0, out is not read or written; the hall is alive, as in take.
        let total = unsafe { ffi::sb_free_seats(self.raw.as_ptr(), std::ptr::null_mut(), 0) };
        // A vector of zeros, not with_capacity and set_len: one unsafe fewer.
        let mut seats = vec![0; total];
        // SAFETY: out points to seats.len() elements of u32, and the library writes at most
        // cap = seats.len() elements. The hall didn't change between the calls: take needs
        // &mut self, and nobody can get one while our &self is alive.
        unsafe { ffi::sb_free_seats(self.raw.as_ptr(), seats.as_mut_ptr(), seats.len()) };
        seats
    }
}

impl Drop for Hall {
    fn drop(&mut self) {
        let _lock = library();
        // SAFETY: self.raw came from sb_new and is freed exactly once: Hall doesn't
        // implement Clone, and nothing can reach it after drop.
        unsafe { ffi::sb_free(self.raw.as_ptr()) }
    }
}

/// Copies the text of the last error before the next one overwrites it.
/// Takes the lock as proof: the function can't be called without it, and it has to be
/// acquired before the call that failed.
fn last_error(_lock: &MutexGuard<'static, ()>) -> SeatError {
    // SAFETY: a function with no arguments, it only returns a pointer.
    let ptr = unsafe { ffi::sb_last_error() };
    // SAFETY: ptr points to the library's static buffer, which ends with a zero and lives
    // as long as the program. The next error will overwrite the buffer, so we copy the
    // string right away, under the same lock as the call that failed.
    let text = unsafe { CStr::from_ptr(ptr) };
    SeatError(text.to_string_lossy().into_owned())
}
