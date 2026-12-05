//! The logos' colours.

use egui::Color32;

/// The night the beam shines through, and the icon's tile.
pub const NIGHT: Color32 = Color32::from_rgb(11, 13, 19);
/// The beam's colours, from its top edge to its bottom: amber, magenta,
/// indigo.
pub const BEAM: [Color32; 3] = [
    Color32::from_rgb(255, 138, 61),
    Color32::from_rgb(227, 64, 126),
    Color32::from_rgb(90, 69, 224),
];
/// The light where the beam starts, in the K.
pub const LAMP: Color32 = Color32::from_rgb(255, 236, 214);
/// The page a logo sits on in light mode: Koi's own light page.
pub const DAY: Color32 = Color32::from_rgb(242, 242, 247);
/// The letters on the day: a deep indigo, the beam's own end in the dark,
/// so they belong with it rather than standing apart in flat black.
pub const DUSK: Color32 = Color32::from_rgb(36, 31, 74);
