//! Which logos there are. Each is the KOI mark with its own glyph on the
//! lens and, if it has one, a word under it. A new logo is a constant here
//! and a line in [`ALL`].

/// What is on the lens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    /// Koi's: a play, for the app that plays.
    Play,
    /// Koi Enhanced's: a plus, for what it adds to the server.
    Plus,
}

/// One of Koi's logos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Logo {
    /// Its package's name, and the name its pictures are made by.
    pub name: &'static str,
    /// What people call it.
    pub title: &'static str,
    /// What is on the lens.
    pub glyph: Glyph,
    /// The word under the mark in a lockup, if any.
    pub word: Option<&'static str>,
    /// Whether it has a wide thumbnail, as Jellyfin's plugin catalogue
    /// shows its plugins.
    pub catalog: bool,
    /// Whether it has a brand sheet: the brand's own logo does, which the
    /// sheet shows in the app it belongs to.
    pub sheet: bool,
}

/// Koi, the app.
pub const KOI: Logo = Logo {
    name: "koi",
    title: "Koi",
    glyph: Glyph::Play,
    word: None,
    catalog: false,
    sheet: true,
};

/// Koi Enhanced, the server plugin that adds what Jellyfin doesn't offer.
pub const KOI_ENHANCED: Logo = Logo {
    name: "koi-enhanced",
    title: "Koi Enhanced",
    glyph: Glyph::Plus,
    word: Some("ENHANCED"),
    catalog: true,
    sheet: false,
};

/// Every logo, for a tool that makes them all.
pub const ALL: [Logo; 2] = [KOI, KOI_ENHANCED];

/// The logo called `name`.
#[must_use]
pub fn named(name: &str) -> Option<Logo> {
    ALL.into_iter().find(|logo| logo.name == name)
}
