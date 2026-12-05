//! The KOI mark and what is built from it: the wordmark, the app icon's
//! tile, the lockup with a word under it, and the mark being built (Koi's
//! setup). Everything is painted into a rectangle at any size.

use std::f32::consts::TAU;
use std::sync::Arc;

use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontFamily, FontId, Mesh, Pos2, Rect, Shape, Stroke, Vec2, vec2};
use koi_glass::drops::{self, Bead, Look};

use crate::colour::{BEAM, LAMP, NIGHT};
use crate::fonts;
use crate::logo::{Glyph, Logo};

/// The icon tile's corner, as a part of its side.
pub const TILE_CORNER: f32 = 0.22;

/// The letters' height, as a part of the wordmark's box; the O across and
/// the room between letters, as parts of the letters' height.
const LETTERS: f32 = 0.62;
const LENS: f32 = 1.0;
const GAP: f32 = 0.12;
/// Where in the K the beam starts, as a part of its width: inside its open
/// arms.
const LAMP_IN_K: f32 = 0.42;
/// The lens: how much it magnifies, the ring of light along its edge, its
/// optics turned up (a wider band that bends light, more parting of
/// colours, a brighter glint and crescent), and its shadow, each against
/// the clear drop's own look ([`drop_look`]).
const ZOOM: f32 = 1.06;
const RIM: f32 = 0.35;
const OPTICS: f32 = 1.6;
const SHADOW: f32 = 1.8;
/// The play on the lens, as a part of the lens across.
const PLAY: f32 = 0.17;
/// How far a play triangle's true middle sits left of where it looks
/// centred, as a part of its radius. Its box's middle is a quarter of the
/// radius right of its true middle, which looks too far right in a round
/// button; its true middle looks too far left. This puts the box's middle a
/// little right of the button's — where play buttons are usually set.
const PLAY_OPTICAL: f32 = 0.17;
/// The plus on the lens: each arm from the middle, and the arms' width, as
/// parts of the lens across. As heavy as the play beside it.
const PLUS_ARM: f32 = 0.165;
const PLUS_WIDTH: f32 = 0.08;
/// How bright the outline of a part not yet built is, of 255.
const BUILD_GHOST: u8 = 40;
/// The word under a lockup: its capitals' height, as a part of the letters'
/// height (it is spaced out to run as wide as they do), and how strongly
/// it is inked.
const WORD: f32 = 0.2;
const WORD_INK: f32 = 0.78;

/// Paints the KOI wordmark centred in `rect`, `glyph` on its lens and its
/// letters in `ink`: the letters most of `rect`'s height, or less if that
/// would be wider than `rect`. It fades with `ui`'s opacity, its glass too.
pub fn wordmark(ui: &egui::Ui, rect: Rect, ink: Color32, glyph: Glyph) {
    let parts = parts(ui, rect);
    beam(ui, parts.apex(), parts.screen);
    parts.letters(ui, ink, ink);
    lens(ui, parts.lens.center(), parts.lens.width(), Some(glyph));
}

/// Where the wordmark drawn in `rect` has its O, the lens.
#[must_use]
pub fn lens_in(ui: &egui::Ui, rect: Rect) -> Rect {
    parts(ui, rect).lens
}

/// Where the wordmark drawn in a rectangle has each of its three parts: for
/// pointing at them, or keeping room around them.
#[derive(Clone, Copy, Debug)]
pub struct Anatomy {
    /// The K's ink: the projector.
    pub k: Rect,
    /// The O: the lens.
    pub lens: Rect,
    /// The I's ink: the screen.
    pub screen: Rect,
}

/// The parts of the wordmark drawn in `rect`.
#[must_use]
pub fn anatomy(ui: &egui::Ui, rect: Rect) -> Anatomy {
    let parts = parts(ui, rect);
    Anatomy {
        k: parts.k,
        lens: parts.lens,
        screen: parts.screen,
    }
}

/// The logo as a square app icon: its lockup on the night's tile, as wide
/// as fits. A picture made of it gets see-through corners outside
/// [`TILE_CORNER`].
pub fn tile(ui: &egui::Ui, rect: Rect, logo: Logo) {
    let s = rect.width();
    ui.painter().rect_filled(rect, s * TILE_CORNER, NIGHT);
    // A logo with a word keeps it on its icon: it is what tells the two
    // apart at a glance.
    lockup(
        ui,
        Rect::from_center_size(rect.center(), vec2(s * 0.86, s * 0.7)),
        logo,
        Color32::WHITE,
    );
}

/// `logo` with its word under it, centred in `rect`, in `ink`. A logo
/// without a word is its wordmark alone.
pub fn lockup(ui: &egui::Ui, rect: Rect, logo: Logo, ink: Color32) {
    let Some(word) = logo.word else {
        wordmark(ui, rect, ink, logo.glyph);
        return;
    };
    // The mark takes the top of the box, the word the rest: laid out as if
    // the mark had the whole height, then lifted so the pair is centred.
    let mark = Rect::from_min_max(
        rect.min,
        Pos2::new(rect.right(), rect.bottom() - rect.height() * 0.24),
    );
    let parts = parts(ui, mark);
    let h = parts.k.height();
    let width = parts.k.union(parts.screen).width();
    let (galley, trailing) = word_galley(ui, word, h, width, ink);
    let gap = h * 0.36;
    let total = h + gap + galley.size().y;
    let lift = (parts.k.top() - (rect.center().y - total * 0.5)).max(0.0);
    let mark = mark.translate(vec2(0.0, -lift));
    wordmark(ui, mark, ink, logo.glyph);
    let parts = parts_of(&parts, -lift);
    // Centred under the letters from the K to the I.
    let letters = parts.k.union(parts.screen);
    let width = galley.size().x - trailing;
    let at = Pos2::new(letters.center().x - width * 0.5, letters.bottom() + gap);
    ui.painter().galley(at, galley, ink);
}

/// The wordmark being built, `progress` of the way (`0.0..=1.0`): a faint
/// outline of the whole mark first; then the K, the lens and the I come up
/// in turn; last the lamp in the K lights and the beam reaches across to
/// the I — the screen turning on.
///
/// Without `with_lens` the O is left out, for a caller that draws it itself
/// (Koi's setup grows it into the drop that opens onto Home).
pub fn building(ui: &mut egui::Ui, rect: Rect, glyph: Glyph, progress: f32, with_lens: bool) {
    let parts = parts(ui, rect);
    let part = |from: f32| ((progress - from) / 0.25).clamp(0.0, 1.0);
    let (k, o, i, light) = (part(0.0), part(0.25), part(0.5), part(0.75));
    let ghost = Color32::from_white_alpha(BUILD_GHOST);
    let apex = parts.apex();
    if light > 0.0 {
        // The beam, reaching from the lamp toward the screen.
        let reach = apex.x + (parts.screen.center().x - apex.x + parts.screen.width()) * light;
        let mut lit = ui.new_child(egui::UiBuilder::new());
        lit.set_clip_rect(Rect::from_min_max(
            Pos2::new(rect.left(), rect.top()),
            Pos2::new(reach, rect.bottom()),
        ));
        beam(&lit, apex, parts.screen);
    }
    let ink = |shown: f32| ghost.lerp_to_gamma(Color32::WHITE, shown);
    parts.letters(ui, ink(k), ink(i));
    if !with_lens {
        return;
    }
    // The lens: its outline until it comes, then its glass, growing in.
    let d = parts.lens.width();
    if o < 1.0 {
        ui.painter()
            .circle_stroke(parts.lens.center(), d * 0.5, Stroke::new(d * 0.02, ghost));
    }
    if o > 0.0 {
        // Multiplied, not set: set, the lens stayed whole while the rest of
        // a fading logo went.
        let mut glass = ui.new_child(egui::UiBuilder::new());
        glass.multiply_opacity(o);
        lens(
            &glass,
            parts.lens.center(),
            d * (0.6 + 0.4 * o),
            Some(glyph),
        );
    }
}

/// Where the wordmark's letters go in a rectangle, and the letters laid out.
struct Parts {
    /// The K's ink, the O's lens and the I's (the screen's) ink.
    k: Rect,
    lens: Rect,
    screen: Rect,
    letter_k: Arc<egui::Galley>,
    letter_i: Arc<egui::Galley>,
    /// Where each letter's ink starts in its galley.
    k_ink: Pos2,
    i_ink: Pos2,
}

impl Parts {
    /// Where the beam starts: the lamp, inside the K's open arms.
    fn apex(&self) -> Pos2 {
        Pos2::new(
            self.k.left() + self.k.width() * LAMP_IN_K,
            self.k.center().y,
        )
    }

    fn letters(&self, ui: &egui::Ui, k: Color32, i: Color32) {
        let painter = ui.painter();
        // Overridden: the galleys are laid out in white, which `galley` keeps.
        painter.galley_with_override_text_color(
            self.k.min - self.k_ink.to_vec2(),
            self.letter_k.clone(),
            k,
        );
        painter.galley_with_override_text_color(
            self.screen.min - self.i_ink.to_vec2(),
            self.letter_i.clone(),
            i,
        );
    }
}

fn parts(ui: &egui::Ui, rect: Rect) -> Parts {
    let (_, k100) = ink(ui, 'K', 100.0);
    let (_, i100) = ink(ui, 'I', 100.0);
    let per_h = |w: f32| w / k100.height().max(1.0);
    let wide = per_h(k100.width()) + 2.0 * GAP + LENS + per_h(i100.width());
    let h = (rect.height() * LETTERS).min(rect.width() * 0.96 / wide);
    let size = 100.0 * h / k100.height().max(1.0);
    let (letter_k, k_ink) = ink(ui, 'K', size);
    let (letter_i, i_ink) = ink(ui, 'I', size);
    let across = h * LENS;
    let gap = h * GAP;
    let total = k_ink.width() + gap + across + gap + i_ink.width();
    let mid = rect.center().y;
    let left = rect.center().x - total * 0.5;
    let k = Rect::from_min_size(Pos2::new(left, mid - h * 0.5), vec2(k_ink.width(), h));
    let lens = Rect::from_center_size(
        Pos2::new(k.right() + gap + across * 0.5, mid),
        Vec2::splat(across),
    );
    let screen = Rect::from_min_size(
        Pos2::new(lens.right() + gap, mid - h * 0.5),
        vec2(i_ink.width(), h),
    );
    Parts {
        k,
        lens,
        screen,
        letter_k,
        letter_i,
        k_ink: k_ink.min,
        i_ink: i_ink.min,
    }
}

/// `parts`, moved down by `dy`.
fn parts_of(parts: &Parts, dy: f32) -> Parts {
    let by = vec2(0.0, dy);
    Parts {
        k: parts.k.translate(by),
        lens: parts.lens.translate(by),
        screen: parts.screen.translate(by),
        letter_k: parts.letter_k.clone(),
        letter_i: parts.letter_i.clone(),
        k_ink: parts.k_ink,
        i_ink: parts.i_ink,
    }
}

/// A projector's beam from `apex` onto `screen` (the I), its far end
/// running in under the screen to its middle, its edges running on into
/// the I's rounded ends so the two read as one shape.
fn beam(ui: &egui::Ui, apex: Pos2, screen: Rect) {
    const ARC: u32 = 14;
    let (top, bottom) = (screen.top(), screen.bottom());
    let far_x = screen.center().x;
    // The top and the bottom of the screen's middle: the I's own ends.
    let end_top = Pos2::new(far_x, top);
    let end_bottom = Pos2::new(far_x, bottom);
    // The outline from the top edge round to the bottom one, apex apart.
    // The I's ends are round, as wide as the letter. Each edge of the beam
    // runs straight from the lamp until it touches the round end, then
    // follows it to the end of the I's middle: the edge flows on into the
    // letter with no corner. An edge aimed at the screen's square corner
    // instead left a sliver of beam showing outside the round end.
    let r = screen.width() * 0.5;
    // The round end drawn a little inside the letter's: its ends are a
    // touch squarer than a half circle, and its ink box is rounded out to
    // whole pixels, so a beam drawn to the very tip shows past it.
    let inset = screen.width() * TIP_INSET;
    // `down` is which way the round end's centre lies from its tip.
    let corner = |end: Pos2, down: f32| -> Vec<Pos2> {
        let end = end + vec2(0.0, down * inset);
        let centre = Pos2::new(far_x, end.y + down * r);
        let touch = touching(apex, centre, r, down);
        let from = (touch - centre).angle();
        let to = (end - centre).angle();
        let mut points = vec![touch];
        points.extend((1..=ARC).map(|n| {
            #[allow(clippy::cast_precision_loss, reason = "a few steps")]
            let t = n as f32 / ARC as f32;
            centre + Vec2::angled(from + (to - from) * t) * r
        }));
        points
    };
    let mut outline = corner(end_top, 1.0);
    outline.extend(corner(end_bottom, -1.0).into_iter().rev());

    // A fan from the apex, each point coloured by how far down the beam it
    // is and how far from the lamp.
    let lamp = LAMP.gamma_multiply(0.9);
    let colour = |p: Pos2| {
        let down = ((p.y - top) / (bottom - top).max(1.0)).clamp(0.0, 1.0);
        let out = ((p.x - apex.x) / (far_x - apex.x).max(1.0)).clamp(0.0, 1.0);
        lamp.lerp_to_gamma(along(down), out)
    };
    let mut mesh = Mesh::default();
    mesh.colored_vertex(apex, lamp);
    for (n, p) in outline.iter().enumerate() {
        mesh.colored_vertex(*p, colour(*p));
        if n > 0 {
            let n = u32::try_from(n).unwrap_or(0);
            mesh.add_triangle(0, n, n + 1);
        }
    }
    // A mesh's edges are not smoothed as egui's own shapes are: the outline
    // gets a fringe one pixel wide, fading out, segment by segment, or its
    // edges show every pixel step.
    let feather = 1.0 / ui.ctx().pixels_per_point();
    let mut round: Vec<Pos2> = vec![apex];
    round.extend(outline.iter().copied());
    round.push(apex);
    let inside = ((apex.to_vec2() + end_top.to_vec2() + end_bottom.to_vec2()) / 3.0).to_pos2();
    for pair in round.windows(2) {
        fringe(
            &mut mesh,
            [(pair[0], colour(pair[0])), (pair[1], colour(pair[1]))],
            inside,
            feather,
        );
    }
    ui.painter().add(Shape::mesh(mesh));
}

/// How far inside the I's ends the beam stops, as a part of the I's width.
const TIP_INSET: f32 = 0.04;

/// Where a line from `from` touches the circle round `centre`, `r` across
/// half: on its top side if `down` is positive (the centre lies below the
/// end it rounds), else on its bottom side.
fn touching(from: Pos2, centre: Pos2, r: f32, down: f32) -> Pos2 {
    let away = from - centre;
    let turn = (r / away.length().max(r)).acos();
    let a = away.angle();
    let [one, other] = [a + turn, a - turn].map(|a| centre + Vec2::angled(a) * r);
    // Screen y grows downwards: the top side has the smaller y.
    if (one.y < other.y) == (down > 0.0) {
        one
    } else {
        other
    }
}

/// Adds to `mesh` a band `width` wide along the edge from one point (with
/// its colour) to another, on the side away from `inside`, fading from the
/// edge's colour to nothing: the smoothing egui gives its own shapes' edges.
fn fringe(mesh: &mut Mesh, [(a, ca), (b, cb)]: [(Pos2, Color32); 2], inside: Pos2, width: f32) {
    let along_edge = (b - a).normalized();
    let mut out = vec2(along_edge.y, -along_edge.x);
    if out.dot(a - inside) < 0.0 {
        out = -out;
    }
    let base = u32::try_from(mesh.vertices.len()).unwrap_or(0);
    mesh.colored_vertex(a, ca);
    mesh.colored_vertex(b, cb);
    mesh.colored_vertex(a + out * width, Color32::TRANSPARENT);
    mesh.colored_vertex(b + out * width, Color32::TRANSPARENT);
    mesh.add_triangle(base, base + 1, base + 2);
    mesh.add_triangle(base + 1, base + 2, base + 3);
}

/// The beam's colour `t` (`0.0..=1.0`) of the way down its far edge: amber
/// to magenta to indigo, mixed in gamma space.
#[must_use]
pub fn along(t: f32) -> Color32 {
    let (a, b, k) = if t < 0.5 {
        (BEAM[0], BEAM[1], t * 2.0)
    } else {
        (BEAM[1], BEAM[2], t * 2.0 - 1.0)
    };
    a.lerp_to_gamma(b, k)
}

/// The clear drop's look for a drop of `radius` points: Koi's splash drop,
/// scaled. Its numbers are written for a drop of 98 points.
fn drop_look(radius: f32) -> Look {
    let k = radius / 98.0;
    Look {
        reach: 44.0 * k,
        bevel: 38.0 * k,
        bend: 32.0 * k,
        dispersion: 0.08,
        glint: 0.9,
        caustic: 0.55,
        rim: 0.3,
        shadow: 0.25,
        shadow_blur: 20.0 * k,
        strength: 1.0,
        reveal: 0.0,
        zoom: 1.0,
        opacity: 1.0,
    }
}

/// The O: a lens `d` across round `o`, with `glyph` on it.
fn lens(ui: &egui::Ui, o: Pos2, d: f32, glyph: Option<Glyph>) {
    let r = d * 0.5;
    let mut look = drop_look(d * 1.1 * 0.22);
    look.zoom = ZOOM;
    look.shadow *= SHADOW;
    look.bevel *= OPTICS;
    look.bend *= OPTICS;
    look.dispersion *= OPTICS;
    look.glint *= OPTICS;
    look.caustic *= OPTICS;
    look.opacity = ui.opacity();
    let around = Rect::from_center_size(o, Vec2::splat(d * 1.5));
    drops::drops(ui, around, &[Bead::round(o, r)], look);
    let painter = ui.painter();
    painter.circle_stroke(
        o,
        r - d * 0.006,
        Stroke::new(d * 0.012, Color32::from_white_alpha(to_u8(RIM * 255.0))),
    );
    match glyph {
        Some(Glyph::Play) => {
            painter.add(play_shape(o, d * PLAY, Color32::WHITE));
        }
        Some(Glyph::Plus) => {
            let (arm, width) = (d * PLUS_ARM, d * PLUS_WIDTH);
            for size in [vec2(arm * 2.0, width), vec2(width, arm * 2.0)] {
                painter.rect_filled(Rect::from_center_size(o, size), width * 0.5, Color32::WHITE);
            }
        }
        None => {}
    }
}

/// A plain play triangle that looks centred on `centre`, `radius` from its
/// true middle to its point.
fn play_shape(centre: Pos2, radius: f32, fill: Color32) -> Shape {
    let middle = centre - vec2(radius * PLAY_OPTICAL, 0.0);
    let points = (0..3)
        .map(|n| {
            #[allow(clippy::cast_precision_loss, reason = "three corners")]
            let a = n as f32 * TAU / 3.0;
            middle + vec2(a.cos(), a.sin()) * radius
        })
        .collect();
    Shape::convex_polygon(points, fill, Stroke::new(radius * 0.35, fill))
}

/// `ch` laid out in the logos' letters at `size`, and where its ink is in
/// the galley.
fn ink(ui: &egui::Ui, ch: char, size: f32) -> (Arc<egui::Galley>, Rect) {
    let font = FontId::new(size, FontFamily::Name(fonts::LETTERS.into()));
    let galley = ui
        .painter()
        .layout_no_wrap(ch.to_string(), font, Color32::WHITE);
    let ink = galley
        .rows
        .first()
        .and_then(|row| {
            row.row.glyphs.first().map(|g| {
                Rect::from_min_size(row.pos + g.pos.to_vec2() + g.uv_rect.offset, g.uv_rect.size)
            })
        })
        .unwrap_or(Rect::NOTHING);
    (galley, ink)
}

/// The word under a lockup, its capitals `WORD` of the letters' height `h`,
/// and the room after its last letter, which centring leaves out.
fn word_galley(
    ui: &egui::Ui,
    word: &str,
    h: f32,
    width: f32,
    ink: Color32,
) -> (Arc<egui::Galley>, f32) {
    // Inter's capitals are about 0.73 of its size.
    let size = h * WORD / 0.73;
    let laid_out = |spacing: f32| {
        let mut job = LayoutJob::default();
        job.append(
            word,
            0.0,
            TextFormat {
                font_id: FontId::new(size, FontFamily::Name(fonts::LABEL.into())),
                color: ink.gamma_multiply(WORD_INK),
                extra_letter_spacing: spacing,
                ..TextFormat::default()
            },
        );
        ui.painter().layout_job(job)
    };
    // Spaced out to run exactly as wide as `width`: the room between its
    // letters is what is left over. Whatever spacing the galley adds past
    // its last letter is measured, not assumed, and left out of centring.
    #[allow(clippy::cast_precision_loss, reason = "a short word")]
    let gaps = word.chars().count().saturating_sub(1).max(1) as f32;
    let tight = laid_out(0.0).size().x;
    let spacing = ((width - tight) / gaps).max(0.0);
    let galley = laid_out(spacing);
    let trailing = (galley.size().x - tight - gaps * spacing).max(0.0);
    (galley, trailing)
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to a byte first"
)]
fn to_u8(value: f32) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}
