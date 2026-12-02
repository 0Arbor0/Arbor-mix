//! victory.exe exports `D3D12SDKVersion` and `D3D12SDKPath` (main.rs): Windows'
//! Direct3D 12 reads them from the process's executable to load Microsoft's
//! newer runtime from `D3D12\` beside it. An executable exports nothing by
//! itself, so the linker is told to.
//!
//! Direct3D 12 reads `D3D12SDKVersion` when `d3d12.dll` is loaded. Imported the
//! usual way, it is loaded before `main` runs, so the version `main` sets from
//! the `D3D12` folder (or Windows' own, without one) came too late and every
//! start asked for 614. Loaded on its first use instead, it reads that version.
//!
//! The locked builds (`arbor-fps`, `arbor-pw`) also carry an icon: `arbor.ico` (arbor-fps) or
//! `arbor-pw.ico` (arbor-pw). Windows takes that icon from the executable's resources,
//! which are normally compiled by `rc.exe`. That tool comes with the Windows
//! SDK and is often not on the PATH of someone who only installed Rust, so the
//! compiled resource file is written here instead: the format is small, and
//! the linker takes a `.res` as one more input.
use std::path::{Path, PathBuf};

fn main() {
    // Naming any file here replaces Cargo's default of rerunning on every
    // change in the package, so the script names itself as well.
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=arbor.ico");
    println!("cargo:rerun-if-changed=arbor-pw.ico");

    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKVersion,DATA");
        println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKPath,DATA");
        println!("cargo:rustc-link-arg-bins=/DELAYLOAD:d3d12.dll");
        println!("cargo:rustc-link-arg-bins=delayimp.lib");

        // arbor-fps wins when both are on, as in `locked.rs`.
        let icon = if std::env::var_os("CARGO_FEATURE_ARBOR_FPS").is_some() {
            Some("arbor.ico")
        } else if std::env::var_os("CARGO_FEATURE_ARBOR_PW").is_some() {
            Some("arbor-pw.ico")
        } else {
            None
        };
        if let Some(icon) = icon {
            let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
            let res = out_dir.join("arbor.res");
            write_icon_res(Path::new(icon), &res);
            println!("cargo:rustc-link-arg-bins={}", res.display());
        }
    }
}

/// Resource type of one icon image.
const RT_ICON: u16 = 3;
/// Resource type of the directory that lists an icon's images.
const RT_GROUP_ICON: u16 = 14;
/// Size of an image's entry in an `.ico` file's directory.
const ICO_ENTRY: usize = 16;

/// Writes `ico` as a compiled resource file: each image as an `RT_ICON` with
/// ids from 1, and one `RT_GROUP_ICON` listing them. Explorer shows the first
/// icon group of an executable, and this is the only one.
fn write_icon_res(ico: &Path, res: &Path) {
    let file = std::fs::read(ico).unwrap_or_else(|e| panic!("reading {}: {e}", ico.display()));
    let u16_at = |at: usize| u16::from_le_bytes([file[at], file[at + 1]]);
    assert!(
        file.len() >= 6 && u16_at(0) == 0 && u16_at(2) == 1,
        "{} is not an icon file",
        ico.display()
    );
    let count = u16_at(4);
    assert!(
        count > 0 && file.len() >= 6 + usize::from(count) * ICO_ENTRY,
        "{} has a truncated directory",
        ico.display()
    );

    // A resource file starts with an empty entry, which is how the linker
    // tells the 32-bit format from the 16-bit one.
    let mut out = Vec::with_capacity(file.len() + 64 * usize::from(count));
    push_resource(&mut out, 0, 0, 0, &[]);

    // The group is the file's own directory with one change: where the file
    // gives each image's offset (4 bytes), the group gives its resource id (2).
    let mut group = file[..6].to_vec();
    for index in 0..count {
        let entry = 6 + usize::from(index) * ICO_ENTRY;
        let u32_at = |at: usize| {
            u32::from_le_bytes([file[at], file[at + 1], file[at + 2], file[at + 3]]) as usize
        };
        let (size, offset) = (u32_at(entry + 8), u32_at(entry + 12));
        let image = offset
            .checked_add(size)
            .and_then(|end| file.get(offset..end))
            .unwrap_or_else(|| panic!("{}: image {index} is out of bounds", ico.display()));
        let id = index + 1;
        // 0x1010 is what rc.exe writes for an icon: moveable and discardable.
        // Windows ignores these flags today.
        push_resource(&mut out, RT_ICON, id, 0x1010, image);
        group.extend_from_slice(&file[entry..entry + 12]);
        group.extend_from_slice(&id.to_le_bytes());
    }
    // And 0x1030 for a group: the same, plus pure.
    push_resource(&mut out, RT_GROUP_ICON, 1, 0x1030, &group);

    std::fs::write(res, out).unwrap_or_else(|e| panic!("writing {}: {e}", res.display()));
}

/// Appends one resource whose type and name are both numbers, which makes its
/// header a fixed 32 bytes. Each resource starts on a multiple of 4 bytes, so
/// the data is padded to one.
fn push_resource(out: &mut Vec<u8>, kind: u16, id: u16, memory_flags: u16, data: &[u8]) {
    let size = u32::try_from(data.len()).expect("a resource is under 4 GiB");
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&32u32.to_le_bytes()); // HeaderSize
    // 0xFFFF before a type or name says that a number follows, not a string.
    for word in [0xFFFF, kind, 0xFFFF, id] {
        out.extend_from_slice(&word.to_le_bytes());
    }
    out.extend_from_slice(&0u32.to_le_bytes()); // DataVersion
    out.extend_from_slice(&memory_flags.to_le_bytes());
    out.extend_from_slice(&0x0409u16.to_le_bytes()); // LanguageId: US English
    out.extend_from_slice(&0u32.to_le_bytes()); // Version
    out.extend_from_slice(&0u32.to_le_bytes()); // Characteristics
    out.extend_from_slice(data);
    out.resize(out.len().next_multiple_of(4), 0);
}
