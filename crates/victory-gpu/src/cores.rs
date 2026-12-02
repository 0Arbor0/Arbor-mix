//! Which processors our own threads run on, where a processor has two kinds
//! of cores. `cpu_sets` and `keep_on_fast_cores` are fxceless/victory-fork's
//! (`framelog.rs`, commit 0b0074e0, GPL-3.0-or-later, as this).

/// The system's processor sets of group 0: each one's id, its efficiency
/// class (higher is faster), its logical processor and its physical core index.
fn cpu_sets() -> Vec<(u32, u8, u8, u8)> {
    use windows_sys::Win32::System::SystemInformation::{GetSystemCpuSetInformation, SYSTEM_CPU_SET_INFORMATION};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut bytes = 0u32;
    // SAFETY: a size query, then the call into a buffer of that size.
    unsafe { GetSystemCpuSetInformation(std::ptr::null_mut(), 0, &mut bytes, GetCurrentProcess(), 0) };
    let mut buffer = vec![0u64; (bytes as usize).div_ceil(8).max(1)];
    // SAFETY: as above; the buffer holds `bytes` bytes, aligned for the records.
    let ok = unsafe { GetSystemCpuSetInformation(buffer.as_mut_ptr().cast(), bytes, &mut bytes, GetCurrentProcess(), 0) };
    let mut sets = Vec::new();
    let mut at = 0usize;
    while ok != 0 && at + size_of::<SYSTEM_CPU_SET_INFORMATION>() <= bytes as usize {
        // SAFETY: a record inside the buffer; each says its own size.
        let info = unsafe { &*(buffer.as_ptr().cast::<u8>().add(at).cast::<SYSTEM_CPU_SET_INFORMATION>()) };
        if info.Size == 0 {
            break;
        }
        // SAFETY: the record's type is CpuSet (the only one there is).
        let set = unsafe { &info.Anonymous.CpuSet };
        if set.Group == 0 {
            sets.push((set.Id, set.EfficiencyClass, set.LogicalProcessorIndex, set.CoreIndex));
        }
        at += info.Size as usize;
    }
    sets
}

/// The sets of the fastest class, if there are slower ones too.
fn fast_of(sets: &[(u32, u8)]) -> Vec<u32> {
    let best = sets.iter().map(|c| c.1).max().unwrap_or(0);
    let fast: Vec<u32> = sets.iter().filter(|c| c.1 == best).map(|c| c.0).collect();
    if fast.len() == sets.len() { Vec::new() } else { fast }
}

/// Whether `victory-submit` should be pinned to its own dedicated physical
/// core (`VICTORY_SUBMIT_PIN=1`, opt-in; works on both hybrid and non-hybrid CPUs).
fn submit_pin() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    // `VICTORY_THREADS_BY_CORES=1` asks for it too, unless `VICTORY_SUBMIT_PIN=0`.
    *ON.get_or_init(|| match std::env::var("VICTORY_SUBMIT_PIN").ok().as_deref().map(str::trim) {
        Some("1") => true,
        Some("0") => false,
        _ => by_cores(),
    })
}

/// Splits one dedicated physical core (its primary logical processor's CPU set id,
/// the remaining sets in `group`, and the carved `CoreIndex`) out of `group`
/// (removing all SMT siblings of that physical core from the remainder).
fn carve_core(sets: &[(u32, u8, u8, u8)], group: &[u32]) -> Option<(u32, Vec<u32>, u8)> {
    let &(_, _, _, core_idx) = sets.iter().rfind(|s| group.contains(&s.0))?;
    let &(primary_id, _, _, _) = sets.iter().find(|s| group.contains(&s.0) && s.3 == core_idx)?;
    let others: Vec<u32> = sets
        .iter()
        .filter(|s| group.contains(&s.0) && s.3 != core_idx)
        .map(|s| s.0)
        .collect();
    (!others.is_empty()).then_some((primary_id, others, core_idx))
}

/// When `VICTORY_SUBMIT_PIN=1`, carves one dedicated physical core (P-core on
/// hybrid CPUs, or a physical core on non-hybrid CPUs) for `victory-submit`,
/// returning `(submit_set_id, worker_fast_sets, all_other_sets)`.
fn carved_submit() -> Option<&'static (u32, Vec<u32>, Vec<u32>)> {
    static CARVED: std::sync::OnceLock<Option<(u32, Vec<u32>, Vec<u32>)>> = std::sync::OnceLock::new();
    CARVED.get_or_init(|| {
        if !submit_pin() {
            return None;
        }
        let sets = cpu_sets();
        let classes: Vec<(u32, u8)> = sets.iter().map(|s| (s.0, s.1)).collect();
        let fast = fast_of(&classes);
        if !fast.is_empty() {
            let (id, remaining_fast, core_idx) = carve_core(&sets, &fast)?;
            let remaining_all: Vec<u32> = sets.iter().filter(|s| s.3 != core_idx).map(|s| s.0).collect();
            Some((id, remaining_fast, remaining_all))
        } else {
            let all: Vec<u32> = sets.iter().map(|s| s.0).collect();
            let (id, remaining_all, _) = carve_core(&sets, &all)?;
            Some((id, remaining_all.clone(), remaining_all))
        }
    }).as_ref()
}

/// `VICTORY_FAST_CORES`: 0: no thread asks; 1: the threads a frame waits for
/// one by one; 2 (the default): the threads they share their work with too;
/// 3: those that work beside the rest as well (lists translated, descriptors
/// made): more threads by then than the fast cores run at a time, while the
/// slow ones stood idle.
fn stage() -> u32 {
    static STAGE: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *STAGE.get_or_init(|| std::env::var("VICTORY_FAST_CORES").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(2))
}

/// Places the single submitting thread (`victory-submit`): when
/// `VICTORY_SUBMIT_PIN=1`, pins it to its own dedicated physical core (no SMT
/// sibling contention, on both hybrid P-cores and non-hybrid CPUs) at
/// `THREAD_PRIORITY_HIGHEST` (unless `VICTORY_SUBMIT_PRIORITY` overrides it).
/// Otherwise delegates to [`keep_on_fast_cores`].
pub(crate) fn keep_submit_core(what: &str) {
    use windows_sys::Win32::System::Threading::{
        GetCurrentThread, SetThreadPriority, SetThreadSelectedCpuSets,
    };
    let Some(&(id, _, _)) = carved_submit() else {
        keep_on_fast_cores(what);
        // `VICTORY_THREADS_BY_CORES=1` with few cores: ahead of the translators.
        if few_cores() {
            // SAFETY: our own thread.
            unsafe { SetThreadPriority(GetCurrentThread(), submit_priority()) };
        }
        return;
    };
    let prio = submit_priority();
    // SAFETY: our own thread.
    unsafe { SetThreadPriority(GetCurrentThread(), prio) };
    let ids = [id];
    // SAFETY: our own thread and a valid system CPU set id.
    if unsafe { SetThreadSelectedCpuSets(GetCurrentThread(), ids.as_ptr(), 1) } != 0 {
        tracing::info!(what, set = id, priority = prio, "submitting thread placed on dedicated physical core (VICTORY_SUBMIT_PIN=1)");
    } else {
        tracing::warn!(what, error = %std::io::Error::last_os_error(), "could not pin submitting thread to dedicated core");
    }
}

/// The priority `victory-submit` runs at: on a core of its own
/// (`VICTORY_SUBMIT_PIN=1`) `VICTORY_SUBMIT_PRIORITY`, else `HIGHEST`;
/// otherwise `VICTORY_HELPER_PRIORITY` if given (what [`ask`] sets it to),
/// else `ABOVE_NORMAL` (`crate::queue::behind`).
fn submit_priority() -> i32 {
    use windows_sys::Win32::System::Threading::{THREAD_PRIORITY_ABOVE_NORMAL, THREAD_PRIORITY_HIGHEST};
    if carved_submit().is_some() || few_cores() {
        return match std::env::var("VICTORY_SUBMIT_PRIORITY").ok().and_then(|v| v.trim().parse::<i32>().ok()) {
            Some(p) => p.clamp(-2, 2),
            None => THREAD_PRIORITY_HIGHEST,
        };
    }
    helper_priority().unwrap_or(THREAD_PRIORITY_ABOVE_NORMAL)
}

/// `VICTORY_LIST_BELOW_SUBMIT` (on unless `0`): a translator priority
/// (`None`: normal) not below the submitting thread's is put one below it.
/// With `VICTORY_HELPER_PRIORITY=1` and no placing, the eight translators ran
/// at `ABOVE_NORMAL`, the submitting thread's own, on a 6-core/12-thread
/// part: 653 ms of translation a frame, off the frame's path (the
/// submitting thread worked 99.5 of 108 ms, the title never waited for room
/// in the line), competing with that thread and its refresh helpers.
fn below_submit(priority: Option<i32>, submit: i32) -> Option<i32> {
    if priority.unwrap_or(0) >= submit { Some((submit - 1).max(-2)) } else { priority }
}

/// The physical cores of group 0's logical processors (0 if not known).
pub(crate) fn physical_cores() -> usize {
    let mut cores: Vec<u8> = cpu_sets().iter().map(|s| s.3).collect();
    cores.sort_unstable();
    cores.dedup();
    cores.len()
}

/// `VICTORY_THREADS_BY_CORES=1` (off by default): our pools are sized by the physical cores the
/// process's threads may run on ([`pool_cores`]), not by logical processors; one core is kept for
/// the submitting thread ([`carved_submit`], unless `VICTORY_SUBMIT_PIN=0`); and with eight such
/// cores or fewer the submitting thread runs at "highest" and the list translators at normal at
/// most, below the helpers the submitting thread waits for (`VICTORY_HELPER_PRIORITY`).
///
/// Why: on a Ryzen 5 7600 (6 cores, 12 threads) the defaults, made for logical processors, gave
/// 8 list translators, 4 wide helpers, 3 landing threads, 6+6+4 for under-writes, records and
/// views and 8 pipeline workers beside the title's threads; the translators
/// (`VICTORY_HELPER_PRIORITY=1`) ran at the submitting thread's own priority, and 653 ms of their
/// time a frame was spent on 12 logical processors in a 108 ms frame while the submitting thread
/// was busy 100 ms of it.
pub(crate) fn by_cores() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var_os("VICTORY_THREADS_BY_CORES").is_some_and(|v| v == "1");
        tracing::info!(on, "our pools sized by physical cores (VICTORY_THREADS_BY_CORES=1: they are)");
        on
    })
}

/// The physical cores among `sets` (`(id, class, logical, core)`) that `allowed` set ids leave
/// (all of them without), at least one.
fn cores_in(sets: &[(u32, u8, u8, u8)], allowed: Option<&[u32]>) -> usize {
    let mut cores: Vec<u8> = sets.iter().filter(|s| allowed.is_none_or(|a| a.contains(&s.0))).map(|s| s.3).collect();
    cores.sort_unstable();
    cores.dedup();
    cores.len().max(1)
}

/// The physical cores our pools run on: group 0's, but the submitting thread's where
/// [`carved_submit`] kept one for it.
pub(crate) fn pool_cores() -> usize {
    let sets = cpu_sets();
    if sets.is_empty() {
        return std::thread::available_parallelism().map_or(4, |n| n.get());
    }
    cores_in(&sets, carved_submit().map(|c| c.2.as_slice()))
}

/// A pool's size: `logical` (as before) unless [`by_cores`], then `by` of [`pool_cores`] (logged).
pub(crate) fn sized(what: &str, logical: usize, by: impl FnOnce(usize) -> usize) -> usize {
    if !by_cores() {
        return logical;
    }
    let cores = pool_cores();
    let threads = by(cores).max(1);
    tracing::info!(what, cores, threads, was = logical, "a pool sized by physical cores (VICTORY_THREADS_BY_CORES=1)");
    threads
}

/// With [`by_cores`]: eight physical cores or fewer, where the submitting thread is put ahead
/// of the threads that translate lists.
fn few_cores() -> bool {
    static FEW: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *FEW.get_or_init(|| by_cores() && pool_cores() <= 8)
}

/// A translator's priority (`None`: normal), normal at most where `few` ([`few_cores`]).
fn few_cap(priority: Option<i32>, few: bool) -> Option<i32> {
    if few { Some(priority.unwrap_or(0).min(0)) } else { priority }
}

/// Places a command-list translator (`victory-list-*`) as
/// [`keep_many_on_fast_cores`] does, then below the submitting thread
/// ([`below_submit`], `VICTORY_LIST_BELOW_SUBMIT=0`: as before).
pub(crate) fn keep_list_worker(what: &str) {
    use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority};
    keep_many_on_fast_cores(what);
    // (What `ask` left it at: `VICTORY_HELPER_PRIORITY`, else normal.)
    let priority = helper_priority();
    let few = few_cap(priority, few_cores());
    let submit = submit_priority();
    let capped = if std::env::var_os("VICTORY_LIST_BELOW_SUBMIT").is_some_and(|v| v == "0") {
        few
    } else {
        below_submit(few, submit)
    };
    if capped == priority {
        return;
    }
    let Some(now) = capped else { return };
    // SAFETY: this thread's own priority.
    let set = unsafe { SetThreadPriority(GetCurrentThread(), now) } != 0;
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        tracing::info!(
            was = priority.unwrap_or(0),
            now,
            submit,
            set,
            "list translators run below the submitting thread (VICTORY_LIST_BELOW_SUBMIT=0: as before)"
        );
    });
}

/// Asks the system to run the calling thread, which a frame waits for, on
/// the fast cores only, where the processor has two kinds. That fork's submit
/// thread was found on a slow one in 1,529 looks of 24,021. (A selection of
/// processors is a preference the scheduler keeps unless nothing of it is
/// free.) The title's threads are not asked for.
pub(crate) fn keep_on_fast_cores(what: &str) {
    ask(what, 1);
}

/// [`keep_on_fast_cores`] for one of the threads a submission's preparing or
/// a landing shares its work with.
pub(crate) fn keep_helper_on_fast_cores(what: &str) {
    ask(what, 2);
}

/// [`keep_on_fast_cores`] for one of many threads whose work is ahead of what
/// a frame waits for.
pub(crate) fn keep_many_on_fast_cores(what: &str) {
    ask(what, 3);
}

/// The priority our own threads that a frame waits for, and those they share
/// their work with, run at (`VICTORY_HELPER_PRIORITY=<n>`, a thread priority
/// from -2 to 2; not given: as made, normal, the submitting thread above
/// normal). A frame's timeline in the first gameplay area (run timeline,
/// 2026-11-26) had such threads woken and not running yet for 4-11 ms of its
/// chain: the listing threads up to 5.4 ms at a time, while the title's own
/// workers held every processor.
fn helper_priority() -> Option<i32> {
    static PRIORITY: std::sync::OnceLock<Option<i32>> = std::sync::OnceLock::new();
    *PRIORITY.get_or_init(|| {
        std::env::var("VICTORY_HELPER_PRIORITY").ok().and_then(|v| v.trim().parse::<i32>().ok()).map(|p| p.clamp(-2, 2))
    })
}

fn ask(what: &str, from: u32) {
    use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, SetThreadSelectedCpuSets};
    if let Some(priority) = helper_priority() {
        // SAFETY: this thread's own priority.
        let set = unsafe { SetThreadPriority(GetCurrentThread(), priority) } != 0;
        tracing::debug!(what, priority, set, "the thread's priority (VICTORY_HELPER_PRIORITY)");
    }
    let pin = carved_submit();
    if stage() < from {
        if let Some((_, _, remaining_all)) = pin {
            // SAFETY: our own thread and a list of the system's own set ids excluding the submit core.
            let ok = unsafe { SetThreadSelectedCpuSets(GetCurrentThread(), remaining_all.as_ptr(), remaining_all.len() as u32) };
            if ok == 0 {
                tracing::warn!(what, error = %std::io::Error::last_os_error(), "the thread could not be kept off the submit core");
            }
        }
        return;
    }
    static FAST: std::sync::OnceLock<(Vec<u32>, usize)> = std::sync::OnceLock::new();
    let (fast, of) = FAST.get_or_init(|| {
        let sets = cpu_sets();
        if let Some((_, remaining_fast, _)) = pin {
            return (remaining_fast.clone(), sets.len());
        }
        let classes: Vec<(u32, u8)> = sets.iter().map(|s| (s.0, s.1)).collect();
        (fast_of(&classes), sets.len())
    });
    // All alike (or nothing known): nothing to ask for.
    if fast.is_empty() {
        return;
    }
    // SAFETY: our own thread and a list of the system's own set ids.
    let ok = unsafe { SetThreadSelectedCpuSets(GetCurrentThread(), fast.as_ptr(), fast.len() as u32) };
    if ok == 0 {
        tracing::warn!(what, error = %std::io::Error::last_os_error(), "the thread could not be kept on the fast cores");
    } else {
        tracing::info!(what, fast = fast.len(), of, "the thread is kept on the fast cores (VICTORY_FAST_CORES=0: not)");
    }
}

/// Whether the threads the submitting thread waits for run at its priority
/// (`VICTORY_HELPER_PRIORITY`, on unless `0`; `VICTORY_AB` can flip it while
/// the title runs): above normal, ahead of the title's threads and of the
/// threads that translate lists. They are the threads that spread its work
/// (`shadow::wide`, the pools of `land`), the one that makes the heaps'
/// records and the one that passes over the heap's views beside the lists.
///
/// On a processor with six cores (i5-12400F, 12 threads) the title's threads
/// and eight translating lists kept every core busy, and the submitting
/// thread (above normal since `queue::behind`) stood waiting for helpers at
/// normal priority that were not running. Measured with `VICTORY_AB` in one
/// run (run10, Series S at 540p, medians of 5-second windows in the world,
/// off / on): 8.6 / 9.6 fps, refreshes 23.1 / 17.6 ms a frame, waiting for
/// the heaps' records 6.2 / 2.5 ms, the card idle behind the submitting
/// thread 24.7 / 13.2 ms. Lowering the translating threads below normal as
/// well made each list call about 5 % slower, with no clear gain of its own.
fn helpers_raised() -> bool {
    crate::toggled!("VICTORY_HELPER_PRIORITY")
}

/// A helper's priority ([`helpers_raised`]). [`Self::keep`] is called before
/// each piece of work; it asks the system only when the switch has changed.
pub(crate) struct Priority {
    applied: Option<bool>,
}

impl Priority {
    pub(crate) fn new() -> Self {
        let mut priority = Self { applied: None };
        priority.keep();
        priority
    }

    pub(crate) fn keep(&mut self) {
        use windows_sys::Win32::System::Threading::{
            GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL, THREAD_PRIORITY_NORMAL,
        };
        let on = helpers_raised();
        if self.applied == Some(on) {
            return;
        }
        let priority = if on { THREAD_PRIORITY_ABOVE_NORMAL } else { THREAD_PRIORITY_NORMAL };
        // SAFETY: our own thread.
        unsafe { SetThreadPriority(GetCurrentThread(), priority) };
        self.applied = Some(on);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fast_cores_are_those_of_the_best_class_if_there_is_a_worse_one() {
        assert_eq!(fast_of(&[(256, 1), (257, 1), (258, 0)]), [256, 257]);
        assert!(fast_of(&[(256, 0), (257, 0)]).is_empty());
        assert!(fast_of(&[]).is_empty());
        assert!(!cpu_sets().is_empty());
        std::thread::spawn(|| keep_on_fast_cores("test")).join().unwrap();
    }

    #[test]
    fn carve_core_excludes_both_smt_siblings() {
        let sets = [
            (256, 0, 0, 0),
            (257, 0, 1, 0),
            (258, 0, 2, 1),
            (259, 0, 3, 1),
        ];
        let all: Vec<u32> = sets.iter().map(|s| s.0).collect();
        assert_eq!(carve_core(&sets, &all), Some((258, vec![256, 257], 1)));
        let single_core = [(256, 0, 0, 0), (257, 0, 1, 0)];
        assert_eq!(carve_core(&single_core, &[256, 257]), None);
    }

    #[test]
    fn list_translators_below_the_submitting_thread() {
        use windows_sys::Win32::System::Threading::THREAD_PRIORITY_BELOW_NORMAL;
        // Below the submitting thread unless already so.
        assert_eq!(below_submit(Some(1), 1), Some(0));
        assert_eq!(below_submit(None, 1), None);
        assert_eq!(below_submit(None, 0), Some(-1));
        assert_eq!(below_submit(Some(THREAD_PRIORITY_BELOW_NORMAL), 2), Some(THREAD_PRIORITY_BELOW_NORMAL));
        assert_eq!(below_submit(Some(2), 2), Some(1));
        assert_eq!(below_submit(Some(-2), -2), Some(-2));
        // Few physical cores (`VICTORY_THREADS_BY_CORES=1`): normal at most.
        assert_eq!(few_cap(Some(1), true), Some(0));
        assert_eq!(few_cap(None, true), Some(0));
        assert_eq!(few_cap(Some(-1), true), Some(-1));
        assert_eq!(few_cap(Some(1), false), Some(1));
        assert_eq!(few_cap(None, false), None);
    }

    #[test]
    fn physical_cores_are_counted_once_and_only_those_allowed() {
        // Six cores, two logical processors each (as a Ryzen 5 7600).
        let sets: Vec<(u32, u8, u8, u8)> = (0..12u8).map(|i| (256 + u32::from(i), 0, i, i / 2)).collect();
        assert_eq!(cores_in(&sets, None), 6);
        let without_last: Vec<u32> = sets.iter().filter(|s| s.3 != 5).map(|s| s.0).collect();
        assert_eq!(cores_in(&sets, Some(&without_last)), 5);
        assert_eq!(cores_in(&sets, Some(&[])), 1);
    }
}
