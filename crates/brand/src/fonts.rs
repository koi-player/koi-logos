//! The logos' typefaces: Nunito Bold for the K and the I, Inter SemiBold
//! for the word under a logo ("ENHANCED"). Both under the SIL Open Font
//! License (`assets/`).

use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily};

/// The egui family the logos' letters are drawn in.
pub const LETTERS: &str = "koi-brand/Nunito Bold";
/// The egui family the word under a logo is drawn in.
pub const LABEL: &str = "koi-brand/Inter SemiBold";

/// Nunito Bold, for a program that registers its typefaces its own way.
pub const NUNITO_BOLD: &[u8] = include_bytes!("../assets/Nunito-Bold.ttf");
/// Inter SemiBold, likewise.
pub const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/Inter-SemiBold.ttf");

/// Adds the logos' two families to `fonts`, leaving everything else as it
/// is.
pub fn add(fonts: &mut FontDefinitions) {
    for (family, bytes) in [(LETTERS, NUNITO_BOLD), (LABEL, INTER_SEMIBOLD)] {
        fonts
            .font_data
            .insert(family.to_owned(), Arc::new(FontData::from_static(bytes)));
        fonts
            .families
            .insert(FontFamily::Name(family.into()), vec![family.to_owned()]);
    }
}
