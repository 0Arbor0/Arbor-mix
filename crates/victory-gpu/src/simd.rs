//! Which code the CPU's hot byte loops run: AVX2 (with BMI1/BMI2, POPCNT and
//! LZCNT, which every processor with AVX2 we run on has) where the processor
//! has it, else the plain code they had before (`VICTORY_SIMD`).
//!
//! The build targets plain x86-64 (no `target-cpu`), so a loop the compiler
//! vectorises gets SSE2 only, and a hand-written AVX2 path has to be chosen
//! at run time. That choice is made once, here, at the first look (the
//! device's creation asks, so the log says it at the start), and kept: a
//! loop asks [`avx2`], one atomic load, never `is_x86_feature_detected!`.
//!
//! `VICTORY_SIMD` (opt-in on this line: not set, the plain code, as before
//! this switch): `1` (or `on`, `auto`) AVX2 where the processor has it;
//! `avx2` the same, said so (a processor without it gets the plain code,
//! and the log says why); `off` (or `sse2`, `0`, not set) the plain code.
//! Any other value: the plain code, said so. Read once, at the start.
//!
//! What it covers (each AVX2 path gives the same bytes and runs as the
//! plain one: the tests beside each compare them): [`crate::shadow`]'s
//! changed runs of a page (`changed_runs`), the merge of a piece shaders
//! wrote with what the title wrote meanwhile (`back_piece`). The compare of
//! 64 KiB pieces with their snapshots (`differing`, `find_pieces`) stays a
//! slice `!=`: memory bound, an AVX2 loop measured 0.86x to 1.39x of it on a
//! Ryzen 7 5800X3D, run to run. The loops that were AVX2 already ([`crate::safecopy`]'s, `word_runs`, the
//! fetch check's hash) stay as they were, under every value: they are the
//! code from before.
//!
//! No AVX-512: the processors this is tuned on (Zen 2, Zen 3) have none, and
//! code that cannot run here is code nobody has seen run.

use std::sync::OnceLock;

/// The code the hot loops run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Level {
    /// The plain code, as before `VICTORY_SIMD`.
    Off,
    /// AVX2 paths where there are any.
    Avx2,
}

impl Level {
    fn name(self) -> &'static str {
        match self {
            Level::Off => "off",
            Level::Avx2 => "avx2",
        }
    }
}

/// Whether the processor has what the AVX2 paths are compiled for.
pub(crate) fn has_avx2() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        std::arch::is_x86_feature_detected!("avx2")
            && std::arch::is_x86_feature_detected!("bmi1")
            && std::arch::is_x86_feature_detected!("bmi2")
            && std::arch::is_x86_feature_detected!("popcnt")
            && std::arch::is_x86_feature_detected!("lzcnt")
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}

/// What `asked` (`VICTORY_SIMD`) gives where the processor has the AVX2 set
/// or not (`has`), and why, where that is not what was asked.
fn choose(asked: Option<&str>, has: bool) -> (Level, Option<&'static str>) {
    let best = if has { Level::Avx2 } else { Level::Off };
    match asked.map(|a| a.trim().to_ascii_lowercase()).as_deref() {
        None | Some("") | Some("off" | "sse2" | "0") => (Level::Off, None),
        Some("1" | "on" | "auto") => (best, None),
        Some("avx2") if has => (Level::Avx2, None),
        Some("avx2") => (Level::Off, Some("the processor has no AVX2 (with BMI1/BMI2, POPCNT, LZCNT): the plain code")),
        // AVX-512 is not built: the best there is.
        Some("avx512") => (best, Some("no AVX-512 paths are built: the best there is")),
        Some(_) => (Level::Off, Some("not 1, on, auto, avx2 or off: the plain code")),
    }
}

/// The code the hot loops run, chosen at the first call and said once.
pub(crate) fn level() -> Level {
    static LEVEL: OnceLock<Level> = OnceLock::new();
    *LEVEL.get_or_init(|| {
        let asked = std::env::var("VICTORY_SIMD").ok();
        let has = has_avx2();
        let (level, why) = choose(asked.as_deref(), has);
        if let Some(why) = why {
            tracing::warn!(asked = asked.as_deref().unwrap_or(""), "VICTORY_SIMD: {why}");
        }
        tracing::info!(
            level = level.name(),
            asked = asked.as_deref().unwrap_or("(not set: off)"),
            avx2 = has,
            "vector code of the CPU's byte loops (VICTORY_SIMD)"
        );
        level
    })
}

/// Whether the hot loops take their AVX2 paths.
#[inline]
pub(crate) fn avx2() -> bool {
    level() == Level::Avx2
}

/// Records the runs of set bits of `bits` (bit `k`: byte `at + k`) as
/// (offset, bytes), joined to the last run where it ends where one begins.
#[inline(always)]
fn push_bits(runs: &mut Vec<(usize, usize)>, at: usize, mut bits: u64) {
    while bits != 0 {
        let first = bits.trailing_zeros();
        let count = (bits >> first).trailing_ones();
        let from = at + first as usize;
        match runs.last_mut() {
            Some((a, n)) if *a + *n == from => *n += count as usize,
            _ => runs.push((from, count as usize)),
        }
        if first + count >= 64 {
            break;
        }
        bits &= u64::MAX << (first + count);
    }
}

/// Records byte `at` as a run of one, joined as [`push_bits`] joins.
#[inline(always)]
fn push_byte(runs: &mut Vec<(usize, usize)>, at: usize) {
    match runs.last_mut() {
        Some((a, n)) if *a + *n == at => *n += 1,
        _ => runs.push((at, 1)),
    }
}

/// The runs of bytes where `now` differs from `was` (their common length),
/// as (offset, bytes) in order, appended to `runs` (which ends before them
/// or is empty): `crate::shadow`'s `changed_runs`, 128 bytes at a time.
///
/// # Safety
/// The processor has AVX2, BMI1, BMI2, POPCNT and LZCNT ([`has_avx2`]).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,bmi1,bmi2,popcnt,lzcnt")]
pub(crate) unsafe fn changed_runs_avx2(now: &[u8], was: &[u8], runs: &mut Vec<(usize, usize)>) {
    use std::arch::x86_64::*;
    let n = now.len().min(was.len());
    let (a, b) = (now.as_ptr(), was.as_ptr());
    let mut i = 0;
    while i + 128 <= n {
        // SAFETY: `i + 128 <= n`, inside both.
        let d: [__m256i; 4] = unsafe {
            std::array::from_fn(|k| {
                _mm256_xor_si256(_mm256_loadu_si256(a.add(i + 32 * k).cast()), _mm256_loadu_si256(b.add(i + 32 * k).cast()))
            })
        };
        let any = _mm256_or_si256(_mm256_or_si256(d[0], d[1]), _mm256_or_si256(d[2], d[3]));
        // Pages that hardly ever differ: one test for 128 bytes, the byte
        // masks only where something differs (a byte differs where its
        // xor is not 0).
        if _mm256_testz_si256(any, any) == 0 {
            let zero = _mm256_setzero_si256();
            let eq: [u32; 4] = std::array::from_fn(|k| _mm256_movemask_epi8(_mm256_cmpeq_epi8(d[k], zero)) as u32);
            push_bits(runs, i, !(u64::from(eq[0]) | u64::from(eq[1]) << 32));
            push_bits(runs, i + 64, !(u64::from(eq[2]) | u64::from(eq[3]) << 32));
        }
        i += 128;
    }
    while i + 32 <= n {
        // SAFETY: `i + 32 <= n`, inside both.
        let eq = unsafe {
            _mm256_movemask_epi8(_mm256_cmpeq_epi8(_mm256_loadu_si256(a.add(i).cast()), _mm256_loadu_si256(b.add(i).cast())))
                as u32
        };
        push_bits(runs, i, u64::from(!eq));
        i += 32;
    }
    while i < n {
        if now[i] != was[i] {
            push_byte(runs, i);
        }
        i += 1;
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A small xorshift: the same bytes every run.
    pub(crate) fn random(seed: u32) -> impl FnMut() -> u32 {
        let mut s = seed.max(1);
        move || {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            s
        }
    }

    /// Whether this processor can run the AVX2 paths; a test of them that
    /// cannot is skipped (and says so).
    pub(crate) fn can_avx2(test: &str) -> bool {
        let has = has_avx2();
        if !has {
            eprintln!("{test}: skipped, the processor has no AVX2 set");
        }
        has
    }

    #[test]
    fn the_switch_is_read_as_documented() {
        assert_eq!(choose(None, true), (Level::Off, None));
        assert_eq!(choose(Some(""), true), (Level::Off, None));
        for on in ["1", "on", "auto", "AUTO"] {
            assert_eq!(choose(Some(on), true), (Level::Avx2, None), "{on}");
            assert_eq!(choose(Some(on), false), (Level::Off, None), "{on}");
        }
        assert_eq!(choose(Some(" AVX2 "), true), (Level::Avx2, None));
        assert_eq!(choose(Some("avx2"), false).0, Level::Off);
        assert!(choose(Some("avx2"), false).1.is_some());
        for off in ["off", "OFF", "sse2", "0"] {
            assert_eq!(choose(Some(off), true), (Level::Off, None), "{off}");
        }
        assert_eq!(choose(Some("avx512"), true).0, Level::Avx2);
        assert_eq!(choose(Some("avx512"), false).0, Level::Off);
        assert!(choose(Some("fast"), true).1.is_some());
        assert_eq!(choose(Some("fast"), true).0, Level::Off);
    }

    /// The plain runs, as `crate::shadow`'s `changed_runs` and `back_piece`
    /// find them.
    fn plain_runs(n: usize, differs: impl Fn(usize) -> bool) -> Vec<(usize, usize)> {
        let mut runs = Vec::new();
        let mut i = 0;
        while i < n {
            while i < n && !differs(i) {
                i += 1;
            }
            let start = i;
            while i < n && differs(i) {
                i += 1;
            }
            if i > start {
                runs.push((start, i - start));
            }
        }
        runs
    }

    /// Pairs of buffers, every length to 300 and some pages, each at an
    /// unaligned start of its own, with differences none, few, many, at the
    /// 32/64/128-byte borders, at the ends, and everywhere.
    pub(crate) fn cases(mut each: impl FnMut(&[u8], &[u8])) {
        let mut r = random(7);
        let mut lens: Vec<usize> = (0..=300).collect();
        lens.extend([511, 512, 513, 1023, 4095, 4096, 4097, 8192 + 77, 65_536]);
        for &len in &lens {
            for (sa, sb) in [(0usize, 0usize), (1, 3), (7, 0), (31, 33)] {
                let room_a: Vec<u8> = (0..len + sa).map(|_| r() as u8).collect();
                let a = &room_a[sa..];
                for how in 0..6u32 {
                    let mut room_b = vec![0u8; len + sb];
                    room_b[sb..].copy_from_slice(a);
                    let b = &mut room_b[sb..];
                    match how {
                        0 => {}
                        1 => b.iter_mut().step_by(97).for_each(|x| *x ^= 1),
                        2 => {
                            for _ in 0..len / 9 + 1 {
                                if len > 0 {
                                    b[r() as usize % len] ^= 0x80;
                                }
                            }
                        }
                        3 => b.iter_mut().for_each(|x| *x = !*x),
                        4 => {
                            for at in [0usize, 31, 63, 64, 127, 128, 191, 255, 256, 4095] {
                                for k in at.saturating_sub(2)..at + 3 {
                                    if k < len {
                                        b[k] ^= 0x10;
                                    }
                                }
                            }
                        }
                        _ => {
                            if len > 0 {
                                b[len - 1] ^= 4;
                                b[0] ^= 4;
                            }
                        }
                    }
                    each(a, &room_b[sb..]);
                }
            }
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn avx2_changed_runs_are_the_plain_ones() {
        if !can_avx2("avx2_changed_runs_are_the_plain_ones") {
            return;
        }
        let mut count = 0;
        cases(|a, b| {
            let mut runs = vec![];
            // SAFETY: checked above.
            unsafe { changed_runs_avx2(a, b, &mut runs) };
            assert_eq!(runs, plain_runs(a.len(), |i| a[i] != b[i]), "{} bytes", a.len());
            count += 1;
        });
        assert!(count > 1000);
        // Lengths that differ: the common part.
        let (a, b) = (vec![1u8; 300], vec![2u8; 200]);
        let mut runs = vec![];
        // SAFETY: checked above.
        unsafe { changed_runs_avx2(&a, &b, &mut runs) };
        assert_eq!(runs, [(0, 200)]);
    }
}
