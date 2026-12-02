//! What a long step that shows no game window says while it works (the
//! preload above all): a line in the console with how far it is and about how
//! long is left, and the same in the console window's title, which the task
//! bar shows even when the window is behind another one or minimized.

use std::time::Instant;

#[cfg(windows)]
unsafe extern "system" {
    fn SetConsoleTitleW(title: *const u16) -> i32;
    fn GetConsoleWindow() -> *mut core::ffi::c_void;
    fn AllocConsole() -> i32;
}

/// The console window's title.
pub(crate) fn title(text: &str) {
    #[cfg(windows)]
    {
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: `wide` is a NUL-terminated UTF-16 string that outlives the call.
        unsafe { SetConsoleTitleW(wide.as_ptr()) };
    }
    #[cfg(not(windows))]
    let _ = text;
}

/// A console window of our own when the program was started with none (a
/// shortcut or a launcher that hides it): a preload with nothing on the
/// screen looks like a start that failed.
pub(crate) fn show_console() {
    #[cfg(windows)]
    // SAFETY: both calls take no arguments and only read or create this process's console.
    unsafe {
        if GetConsoleWindow().is_null() {
            AllocConsole();
        }
    }
}

/// `about 4 min left`, from what `done` of `total` took since `began`; empty
/// while there is too little to tell from.
fn left(done: usize, total: usize, began: Instant) -> String {
    let elapsed = began.elapsed().as_secs_f64();
    if done == 0 || done >= total || elapsed < 5.0 {
        return String::new();
    }
    let seconds = elapsed / done as f64 * (total - done) as f64;
    if seconds < 90.0 { ", about a minute left".to_owned() } else { format!(", about {:.0} min left", seconds / 60.0) }
}

/// A step begins: said at once, so that a step with little to do (or a slow
/// CPU) does not leave the step before it in the title.
pub(crate) fn begin(step: &str) {
    println!("step {step}: starting");
    title(&format!("Preloading shaders, step {step}. The game opens when this ends."));
}

/// One line of a preload's step, and the window's title with it.
/// `step` is `"1 of 3: translating shaders"` and the like; `total` 0: not known.
pub(crate) fn progress(step: &str, done: usize, total: usize, began: Instant) {
    let how_far = if total > 0 {
        format!("{done} of {total} ({:.0} %)", done as f64 * 100.0 / total as f64)
    } else {
        format!("{done}")
    };
    let left = left(done, total, began);
    println!("step {step}: {how_far}, {:.0} s{left}", began.elapsed().as_secs_f64());
    let short = if total > 0 { format!("{:.0} %", done as f64 * 100.0 / total as f64) } else { format!("{done}") };
    title(&format!("Preloading shaders, step {step}: {short}{left}. The game opens when this ends."));
}
