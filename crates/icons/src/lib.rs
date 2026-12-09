//! Koi's app icon as pictures, for where a program can't draw it with
//! `koi-brand`: the icon in its executable, which Explorer and the taskbar
//! show before it runs, and its window's icon, set before there is anything
//! to draw with.
//!
//! The pictures are the ones a release publishes, rendered by CI from the
//! same drawing. CI renders them again on every push and fails if these
//! differ, so pinning this crate at a commit pins the icon that commit
//! draws.

/// Koi's `icon.ico`: the tile at every size up to 256.
pub const KOI_ICO: &[u8] = include_bytes!("../koi/icon.ico");

/// Where [`KOI_ICO`] is on disk, for a build script that hands a resource
/// compiler a file rather than bytes.
pub const KOI_ICO_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/koi/icon.ico");

/// Koi's tile, 256 pixels square, as PNG.
pub const KOI_PNG_256: &[u8] = include_bytes!("../koi/icon-256.png");
