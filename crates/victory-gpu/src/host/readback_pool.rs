//! Read-back buffers kept for reuse (`VICTORY_READBACK_POOL=1`; off by
//! default): a buffer of at most 1 MiB that a host list copied texels into
//! goes, once the list is reset (its submissions have run), into a pool by
//! its exact size, at most 32 MiB in all, instead of being released; the
//! next read back of that size takes it instead of a `CreateCommittedResource`.
//! Each one carries the host fence value that covers every submission up to
//! when it was given back, and is taken only once the card has reached it.
//! (After valhalla-xmem `9f573f8e`, lobomfz: texback readback recycling.)

use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::sync::atomic::AtomicU64;

/// The largest buffer kept.
pub(super) const LARGEST: u64 = 1 << 20;
/// The most bytes kept in all (each counted in 64 KiB pages, as placed).
pub(super) const MOST: u64 = 32 << 20;

/// Whether the pool is on (`VICTORY_READBACK_POOL=1`).
pub(super) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var_os("VICTORY_READBACK_POOL").is_some_and(|v| v == "1");
        if on {
            tracing::info!(
                largest = LARGEST,
                most = MOST,
                "read-back buffers are kept for reuse once their lists have run (VICTORY_READBACK_POOL=1)"
            );
        }
        on
    })
}

/// Whether a buffer of `size` bytes goes in the pool.
pub(super) fn fits(size: u64) -> bool {
    (1..=LARGEST).contains(&size)
}

fn charge(size: u64) -> u64 {
    size.next_multiple_of(1 << 16)
}

/// Taken from the pool, made anew, given back, let go (pool full or the
/// fence value unknown).
pub(super) static STATS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

/// Buffers by exact size, each with the fence value the card must reach
/// before it is used again.
pub(super) struct Pool<T> {
    by_size: BTreeMap<u64, Vec<(u64, T)>>,
    bytes: u64,
}

impl<T> Pool<T> {
    pub(super) const fn new() -> Self {
        Self { by_size: BTreeMap::new(), bytes: 0 }
    }

    /// A buffer of `size` bytes whose fence value the card has reached
    /// (`completed`), if one is kept.
    pub(super) fn take(&mut self, size: u64, completed: u64) -> Option<T> {
        let group = self.by_size.get_mut(&size)?;
        let i = group.iter().position(|&(fence, _)| fence <= completed)?;
        let (_, item) = group.swap_remove(i);
        if group.is_empty() {
            self.by_size.remove(&size);
        }
        self.bytes -= charge(size);
        Some(item)
    }

    /// Keeps `item` of `size` bytes, used again once the card reaches
    /// `fence`; handed back if it does not fit.
    pub(super) fn give(&mut self, size: u64, fence: u64, item: T) -> Result<(), T> {
        if !fits(size) || self.bytes + charge(size) > MOST {
            return Err(item);
        }
        self.bytes += charge(size);
        self.by_size.entry(size).or_default().push((fence, item));
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn bytes(&self) -> u64 {
        self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_buffers_whose_fence_has_passed_are_taken() {
        let mut pool = Pool::new();
        assert!(pool.give(4096, 10, "a").is_ok());
        assert_eq!(pool.take(4096, 9), None);
        assert_eq!(pool.take(2048, 10), None);
        assert_eq!(pool.take(4096, 10), Some("a"));
        assert_eq!(pool.take(4096, 10), None);
        assert_eq!(pool.bytes(), 0);
    }

    #[test]
    fn a_passed_one_is_found_behind_one_still_in_flight() {
        let mut pool = Pool::new();
        assert!(pool.give(256, 50, 1).is_ok());
        assert!(pool.give(256, 5, 2).is_ok());
        assert_eq!(pool.take(256, 20), Some(2));
        assert_eq!(pool.take(256, 20), None);
        assert_eq!(pool.take(256, 50), Some(1));
    }

    #[test]
    fn large_ones_and_past_the_cap_are_not_kept() {
        let mut pool = Pool::new();
        assert_eq!(pool.give(LARGEST + 1, 0, 0), Err(0));
        assert_eq!(pool.give(0, 0, 0), Err(0));
        for i in 0..32 {
            assert!(pool.give(LARGEST, 0, i).is_ok());
        }
        assert_eq!(pool.bytes(), MOST);
        assert_eq!(pool.give(1, 0, 99), Err(99));
        assert_eq!(pool.take(LARGEST, 0), Some(0)); // the oldest whose fence has passed comes back first
        assert!(pool.give(1, 0, 99).is_ok());
        assert_eq!(pool.bytes(), MOST - LARGEST + (1 << 16));
    }
}
