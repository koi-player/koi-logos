//! Koi's logos, drawn with egui and Koi's own glass: the one place they
//! come from. Koi draws them live with this (its splash, its setup), and
//! `koi-logos` renders every picture of them from it, so a logo never
//! exists in two versions.
//!
//! **KOI**: the K a letter whose open arms are a projector, the O a lens of
//! the clearest glass, the I the screen the beam lands on — the beam's edges
//! curving into the I so the two read as one shape. What is on the lens
//! says which logo it is ([`Glyph`]): Koi's play, Koi Enhanced's plus.
//!
//! The lens is `koi_glass::drops`, which has no tint, no frost and no
//! outline and is seen by how it bends the light behind it. It is real
//! glass: it bends what was painted under it in the same frame, so the
//! logos are drawn by egui on a glow renderer, never as vector files.
//!
//! Before drawing, add the logo's typefaces to egui's fonts ([`fonts::add`]).

pub mod colour;
pub mod fonts;
pub mod logo;
mod mark;

pub use logo::{Glyph, Logo};
pub use mark::{Anatomy, TILE_CORNER, along, anatomy, building, lens_in, lockup, tile, wordmark};
