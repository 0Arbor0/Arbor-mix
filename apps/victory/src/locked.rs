//! Arbor-mix locked builds (`--features arbor-fps` or `--features arbor-pw`):
//! a victory.exe that plays one fixed profile, the one we measured, and
//! nothing else.
//!
//! - Its switches are the profile's: `--set`, the `VICTORY_...` variables of
//!   the surroundings (all but the folders, `play::KEPT`) and what the F1
//!   menu saved (`victory-settings.txt`) are not read, and the command line's
//!   options (`--res`, `--dlss`, `--fps` ...) are ignored.
//! - The F1 menu does not open (`VICTORY_LOCKED`, read by the layer).
//! - Only `play` (also a start with no command), and the commands play
//!   itself runs (`preload`, `warm`) or needs (`get-dlss`, `get-d3d12`), are
//!   taken.
//! - Before the first start, and again once the runs have written down more
//!   pipelines than the last preload made, the shaders are preloaded
//!   (`victory preload`: every shader translated, the pipelines earlier runs
//!   made built into the driver's cache). It cannot be skipped: a preload
//!   that fails or is stopped means no start.

/// One locked profile.
#[cfg_attr(not(any(feature = "arbor-fps", feature = "arbor-pw")), allow(dead_code))]
pub(crate) struct Profile {
    /// The build's name, in the log and the window.
    pub(crate) name: &'static str,
    /// `play --res`: 1440, 1080to1440 or 4k.
    pub(crate) res: &'static str,
    /// `play --dlss`: off, dlaa, quality, balanced or performance.
    pub(crate) dlss: &'static str,
    /// Frames a second at most; `None`: the title's own cap
    /// (no `VICTORY_FRAME_INTERVAL_US`).
    pub(crate) fps: Option<u32>,
    /// Switches put over `play::SETTINGS` (an empty value removes one).
    pub(crate) set: &'static [(&'static str, &'static str)],
}

/// The most frames a second we measured (RTX 5070 Ti, Ryzen 7 9700X).
#[cfg(feature = "arbor-fps")]
pub(crate) const PROFILE: Option<&Profile> = Some(&Profile {
    name: "Arbor-mix FPS",
    res: "1440",
    dlss: "quality",
    fps: Some(1000),
    // As measured (p88 v1): textures kept to 86% of the budget, the water's tiled light left out.
    set: &[("VICTORY_TEXTURE_ROOM_PERCENT", "86"), ("VICTORY_WATER_LIGHT", "0")],
});

/// PortWatch Lab's: 3840x2160 output, DLSS Quality (2560x1440 scene), no frame
/// generation, no ray tracing (the layer has none on), the title's own cap.
#[cfg(all(feature = "arbor-pw", not(feature = "arbor-fps")))]
pub(crate) const PROFILE: Option<&Profile> = Some(&Profile {
    name: "Arbor-mix PortWatch",
    res: "4k",
    dlss: "quality",
    fps: None,
    set: &[],
});

#[cfg(not(any(feature = "arbor-fps", feature = "arbor-pw")))]
pub(crate) const PROFILE: Option<&Profile> = None;

/// Whether this is a locked build.
pub(crate) const fn on() -> bool {
    PROFILE.is_some()
}
