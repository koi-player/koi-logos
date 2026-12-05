//! The brand sheet: the logo, its colours, its parts and the room it
//! needs, the typefaces, the logo in use, and the app icon at the sizes it
//! ships, on one page, in a dark and a light version. Everything on it is
//! drawn by `koi-brand`, so it shows the logo exactly as it is.

use egui::{Align2, Color32, FontFamily, FontId, Mesh, Pos2, Rect, Shape, Stroke, Vec2, vec2};
use image::RgbaImage;
use koi_brand::colour::{BEAM, DAY, DUSK, LAMP, NIGHT};
use koi_brand::{Logo, along, anatomy, fonts, tile, wordmark};

use crate::render;

/// The family the sheet's running text is set in: Inter Regular.
pub(crate) const BODY: &str = "koi-logos/Inter Regular";
/// Inter Regular, for [`BODY`].
pub(crate) const INTER_REGULAR: &[u8] = include_bytes!("../assets/Inter-Regular.ttf");

/// The page, in points; drawn at two pixels a point.
const W: f32 = 1600.0;
const H: f32 = 2620.0;
const SCALE: f32 = 2.0;
/// The margin round the page.
const M: f32 = 60.0;
/// The icon sizes shown at their real pixels, and where their row stands.
const ICONS: [u32; 7] = [256, 128, 64, 48, 32, 24, 16];
const ICON_ROW: Pos2 = Pos2::new(110.0, 2510.0);

/// The sheet's colours: one set for the night, one for the day.
#[derive(Clone, Copy)]
struct Theme {
    page: Color32,
    hero: Color32,
    card: Color32,
    edge: Color32,
    text: Color32,
    muted: Color32,
    /// The logo's letters on this page.
    ink: Color32,
}

const DARK: Theme = Theme {
    page: NIGHT,
    hero: Color32::from_rgb(14, 16, 24),
    card: Color32::from_rgb(20, 23, 32),
    // White at 16 alpha, premultiplied, since that constructor is const.
    edge: Color32::from_rgba_premultiplied(16, 16, 16, 16),
    text: Color32::from_rgb(236, 238, 244),
    muted: Color32::from_rgb(150, 156, 172),
    ink: Color32::WHITE,
};

const LIGHT: Theme = Theme {
    page: DAY,
    hero: Color32::WHITE,
    card: Color32::WHITE,
    edge: Color32::from_black_alpha(14),
    text: Color32::from_rgb(26, 24, 44),
    muted: Color32::from_rgb(98, 102, 118),
    ink: DUSK,
};

/// Both sheets of `logo`, dark then light; `icon` is its app icon at 1024
/// pixels, scaled down for the row of sizes.
pub(crate) fn sheets(logo: Logo, icon: &RgbaImage) -> Result<[RgbaImage; 2], String> {
    Ok([sheet(logo, DARK, icon)?, sheet(logo, LIGHT, icon)?])
}

fn sheet(logo: Logo, theme: Theme, icon: &RgbaImage) -> Result<RgbaImage, String> {
    let mut page = render::draw_at(vec2(W, H), SCALE, theme.page, move |ui, _| {
        draw(ui, logo, theme);
    })?;
    // The icons as shipped, pixel for pixel: put in after drawing, since
    // the page is drawn at two pixels a point.
    let mut x = ICON_ROW.x;
    for size in ICONS {
        let small = crate::picture::scaled(icon, size, size);
        #[allow(
            clippy::cast_possible_truncation,
            reason = "a pixel position on the sheet"
        )]
        let (px, py) = (
            (x * SCALE) as i64,
            (ICON_ROW.y * SCALE) as i64 - i64::from(size),
        );
        image::imageops::overlay(&mut page, &small, px, py);
        #[allow(clippy::cast_precision_loss, reason = "an icon's side")]
        let points = size as f32 / SCALE;
        x += points + 44.0;
    }
    Ok(page)
}

fn nunito(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(fonts::LETTERS.into()))
}

fn inter(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BODY.into()))
}

fn inter_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(fonts::LABEL.into()))
}

fn hex(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

fn say(ui: &egui::Ui, at: Pos2, align: Align2, words: &str, font: FontId, colour: Color32) {
    ui.painter().text(at, align, words, font, colour);
}

fn card(ui: &egui::Ui, rect: Rect, fill: Color32, theme: Theme) {
    ui.painter().rect(
        rect,
        18.0,
        fill,
        Stroke::new(1.0, theme.edge),
        egui::StrokeKind::Inside,
    );
}

fn section(ui: &egui::Ui, y: f32, title: &str, note: &str, theme: Theme) {
    say(
        ui,
        Pos2::new(M, y),
        Align2::LEFT_BOTTOM,
        title,
        nunito(30.0),
        theme.text,
    );
    say(
        ui,
        Pos2::new(W - M, y - 4.0),
        Align2::RIGHT_BOTTOM,
        note,
        inter(14.0),
        theme.muted,
    );
}

fn draw(ui: &egui::Ui, logo: Logo, theme: Theme) {
    hero(ui, logo, theme);
    colours(ui, theme);
    parts(ui, logo, theme);
    typefaces(ui, theme);
    in_use(ui, logo, theme);
    icon_row(ui, theme);
}

/// The logo, large.
fn hero(ui: &egui::Ui, logo: Logo, theme: Theme) {
    let hero = Rect::from_min_max(Pos2::new(M, 40.0), Pos2::new(W - M, 470.0));
    card(ui, hero, theme.hero, theme);
    wordmark(
        ui,
        Rect::from_center_size(Pos2::new(W * 0.5, 230.0), vec2(900.0, 330.0)),
        theme.ink,
        logo.glyph,
    );
    let name = ui
        .painter()
        .layout_no_wrap(logo.title.to_owned(), nunito(26.0), theme.text);
    let name_width = name.size().x;
    ui.painter()
        .galley(Pos2::new(M + 32.0, 440.0 - name.size().y), name, theme.text);
    say(
        ui,
        Pos2::new(M + 32.0 + name_width + 12.0, 437.0),
        Align2::LEFT_BOTTOM,
        "Brand sheet  ·  a native Jellyfin client",
        inter(15.0),
        theme.muted,
    );
    say(
        ui,
        Pos2::new(W - M - 32.0, 437.0),
        Align2::RIGHT_BOTTOM,
        "Every picture here is drawn by koi-brand, with the real glass",
        inter(15.0),
        theme.muted,
    );
}

/// The colours, and the beam's gradient.
fn colours(ui: &egui::Ui, theme: Theme) {
    section(
        ui,
        550.0,
        "Colour",
        "The beam runs amber to indigo, top to bottom",
        theme,
    );
    let swatches = [
        (NIGHT, "Night", "Tile, dark backgrounds"),
        (BEAM[0], "Amber", "Beam, top edge"),
        (BEAM[1], "Magenta", "Beam, middle"),
        (BEAM[2], "Indigo", "Beam, bottom edge"),
        (LAMP, "Lamp", "Where the beam starts"),
        (Color32::WHITE, "White", "Letters on the night"),
        (DUSK, "Dusk", "Letters on the day"),
    ];
    let gap = 16.0;
    #[allow(clippy::cast_precision_loss, reason = "a few swatches")]
    let count = swatches.len() as f32;
    let sw = (W - 2.0 * M - (count - 1.0) * gap) / count;
    for (n, (colour, name, role)) in swatches.into_iter().enumerate() {
        #[allow(clippy::cast_precision_loss, reason = "a few swatches")]
        let x = M + n as f32 * (sw + gap);
        let rect = Rect::from_min_size(Pos2::new(x, 575.0), vec2(sw, 250.0));
        card(ui, rect, theme.card, theme);
        let chip = Rect::from_min_size(rect.min, vec2(sw, 140.0));
        ui.painter().rect(
            chip,
            egui::CornerRadius {
                nw: 18,
                ne: 18,
                sw: 0,
                se: 0,
            },
            colour,
            Stroke::new(1.0, theme.edge),
            egui::StrokeKind::Inside,
        );
        let left = x + 16.0;
        let line = |y: f32, words: &str, font: FontId, colour: Color32| {
            say(
                ui,
                Pos2::new(left, 575.0 + y),
                Align2::LEFT_TOP,
                words,
                font,
                colour,
            );
        };
        line(158.0, name, inter_bold(17.0), theme.text);
        line(184.0, &hex(colour), inter(15.0), theme.text);
        line(
            206.0,
            &format!("{}  {}  {}", colour.r(), colour.g(), colour.b()),
            inter(13.0),
            theme.muted,
        );
        line(226.0, role, inter(13.0), theme.muted);
    }
    // The beam's gradient, as it runs down the I.
    let bar = Rect::from_min_size(Pos2::new(M, 845.0), vec2(W - 2.0 * M, 36.0));
    let mut mesh = Mesh::default();
    let steps = 64_u32;
    for n in 0..=steps {
        #[allow(clippy::cast_precision_loss, reason = "a few steps")]
        let t = n as f32 / steps as f32;
        let x = bar.left() + bar.width() * t;
        mesh.colored_vertex(Pos2::new(x, bar.top()), along(t));
        mesh.colored_vertex(Pos2::new(x, bar.bottom()), along(t));
        if n > 0 {
            let i = 2 * n;
            mesh.add_triangle(i - 2, i - 1, i);
            mesh.add_triangle(i - 1, i, i + 1);
        }
    }
    ui.painter().add(Shape::mesh(mesh));
    say(
        ui,
        bar.left_bottom() + vec2(0.0, 8.0),
        Align2::LEFT_TOP,
        "Beam gradient: Amber → Magenta → Indigo, mixed in gamma space",
        inter(13.0),
        theme.muted,
    );
}

/// The logo's three parts, and the room it needs.
fn parts(ui: &egui::Ui, logo: Logo, theme: Theme) {
    section(
        ui,
        980.0,
        "Anatomy",
        "KOI: a projector, a lens and a screen",
        theme,
    );
    let box_ = Rect::from_min_max(Pos2::new(M, 1005.0), Pos2::new(1010.0, 1420.0));
    card(ui, box_, theme.card, theme);
    let mark = Rect::from_center_size(box_.center(), vec2(620.0, 240.0));
    wordmark(ui, mark, theme.ink, logo.glyph);
    let parts = anatomy(ui, mark);
    let callout = |from: Pos2, to: Pos2, title: &str, line: &str, align: Align2| {
        // The line meets a label above the mark under its words, one below
        // it over them.
        let end = if to.y < from.y {
            to + vec2(0.0, 48.0)
        } else {
            to - vec2(0.0, 6.0)
        };
        ui.painter()
            .line_segment([from, end], Stroke::new(1.0, theme.muted));
        ui.painter().circle_filled(from, 3.5, theme.text);
        say(
            ui,
            to + vec2(0.0, 6.0),
            align,
            title,
            inter_bold(15.0),
            theme.text,
        );
        say(
            ui,
            to + vec2(0.0, 26.0),
            align,
            line,
            inter(13.0),
            theme.muted,
        );
    };
    callout(
        parts.k.center_top() + vec2(-parts.k.width() * 0.2, 6.0),
        Pos2::new(box_.left() + 40.0, box_.top() + 44.0),
        "K: the projector",
        "Nunito Bold; the lamp sits 42% into its arms",
        Align2::LEFT_TOP,
    );
    callout(
        parts.lens.center_bottom() - vec2(0.0, 4.0),
        Pos2::new(parts.lens.center().x - 120.0, box_.bottom() - 70.0),
        "O: the lens",
        "Clear drop glass, a 35% rim, its glyph optically centred",
        Align2::LEFT_TOP,
    );
    callout(
        parts.screen.center_top() + vec2(0.0, 4.0),
        Pos2::new(box_.right() - 40.0, box_.top() + 44.0),
        "I: the screen",
        "The beam's edges curve in over 12% of its height",
        Align2::RIGHT_TOP,
    );
    clear_space(ui, logo, theme);
}

/// The room the logo needs, beside its parts.
fn clear_space(ui: &egui::Ui, logo: Logo, theme: Theme) {
    let room = Rect::from_min_max(Pos2::new(1030.0, 1005.0), Pos2::new(W - M, 1420.0));
    card(ui, room, theme.card, theme);
    let small = Rect::from_center_size(room.center() - vec2(0.0, 20.0), vec2(300.0, 120.0));
    wordmark(ui, small, theme.ink, logo.glyph);
    let p = anatomy(ui, small);
    let ink = p.k.union(p.lens).union(p.screen);
    let clear = ink.expand(p.lens.width() * 0.5);
    let dashed = [
        clear.left_top(),
        clear.right_top(),
        clear.right_bottom(),
        clear.left_bottom(),
        clear.left_top(),
    ];
    ui.painter().extend(Shape::dashed_line(
        &dashed,
        Stroke::new(1.0, BEAM[0]),
        6.0,
        5.0,
    ));
    ui.painter().rect_stroke(
        ink,
        0.0,
        Stroke::new(1.0, theme.muted.gamma_multiply(0.5)),
        egui::StrokeKind::Outside,
    );
    say(
        ui,
        room.center_top() + vec2(0.0, 30.0),
        Align2::CENTER_TOP,
        "Clear space",
        inter_bold(15.0),
        theme.text,
    );
    say(
        ui,
        room.center_bottom() - vec2(0.0, 56.0),
        Align2::CENTER_TOP,
        "Keep half the O's width clear on every side.",
        inter(13.0),
        theme.muted,
    );
    say(
        ui,
        room.center_bottom() - vec2(0.0, 36.0),
        Align2::CENTER_TOP,
        "Smallest: letters 16 px tall; below that, the icon.",
        inter(13.0),
        theme.muted,
    );
}

/// The typefaces.
fn typefaces(ui: &egui::Ui, theme: Theme) {
    section(
        ui,
        1520.0,
        "Type",
        "Nunito is for the logo alone; Koi speaks Inter",
        theme,
    );
    let type_card = Rect::from_min_max(Pos2::new(M, 1545.0), Pos2::new(W - M, 1790.0));
    card(ui, type_card, theme.card, theme);
    let col = (type_card.width() - 64.0) / 3.0;
    let faces: [(&str, &str, FontId, &str); 3] = [
        ("Nunito Bold", "The wordmark", nunito(64.0), "KOI Aa"),
        (
            "Inter",
            "Titles, body, captions; the word in a lockup",
            inter_bold(56.0),
            "Aa 123",
        ),
        (
            "Segoe UI",
            "Control labels in Koi (the system's)",
            inter(56.0),
            "Aa 123",
        ),
    ];
    for (n, (name, use_, font, sample)) in faces.into_iter().enumerate() {
        #[allow(clippy::cast_precision_loss, reason = "three columns")]
        let x = type_card.left() + 32.0 + n as f32 * col;
        say(
            ui,
            Pos2::new(x, 1580.0),
            Align2::LEFT_TOP,
            sample,
            font,
            theme.text,
        );
        say(
            ui,
            Pos2::new(x, 1700.0),
            Align2::LEFT_TOP,
            name,
            inter_bold(17.0),
            theme.text,
        );
        say(
            ui,
            Pos2::new(x, 1726.0),
            Align2::LEFT_TOP,
            use_,
            inter(13.0),
            theme.muted,
        );
    }
    say(
        ui,
        Pos2::new(type_card.left() + 32.0 + 2.0 * col, 1746.0),
        Align2::LEFT_TOP,
        "(sample set in Inter)",
        inter(12.0),
        theme.muted,
    );
}

/// The logo where it is used: on the night, over artwork, on the splash
/// and on the day.
fn in_use(ui: &egui::Ui, logo: Logo, theme: Theme) {
    section(
        ui,
        1890.0,
        "In use",
        "The lens is glass: it bends whatever is behind it",
        theme,
    );
    let tile_w = (W - 2.0 * M - 3.0 * 20.0) / 4.0;
    let place = |n: f32| {
        Rect::from_min_size(
            Pos2::new(M + n * (tile_w + 20.0), 1915.0),
            vec2(tile_w, 300.0),
        )
    };
    // On the night.
    let night = place(0.0);
    card(ui, night, NIGHT, theme);
    wordmark(
        ui,
        night.shrink2(vec2(30.0, 80.0)),
        Color32::WHITE,
        logo.glyph,
    );
    over_artwork(ui, logo, place(1.0));
    splash(ui, logo, place(2.0), theme);
    // On the day: dusk letters, or the tile.
    let day = place(3.0);
    card(ui, day, DAY, theme);
    wordmark(
        ui,
        Rect::from_center_size(day.center() - vec2(0.0, 70.0), vec2(220.0, 80.0)),
        DUSK,
        logo.glyph,
    );
    tile(
        ui,
        Rect::from_center_size(day.center() + vec2(0.0, 48.0), Vec2::splat(110.0)),
        logo,
    );
    for (n, caption) in ["On the night", "Over artwork", "The splash", "On the day"]
        .into_iter()
        .enumerate()
    {
        #[allow(clippy::cast_precision_loss, reason = "four tiles")]
        let rect = place(n as f32);
        say(
            ui,
            rect.left_bottom() + vec2(4.0, 10.0),
            Align2::LEFT_TOP,
            caption,
            inter(13.0),
            theme.muted,
        );
    }
}

/// The logo over a wall of colourful posters, darkened.
fn over_artwork(ui: &egui::Ui, logo: Logo, art: Rect) {
    ui.painter()
        .with_clip_rect(art)
        .rect_filled(art, 18.0, Color32::BLACK);
    let posters = [
        (64, 120, 200),
        (214, 92, 60),
        (40, 160, 130),
        (230, 180, 60),
        (150, 70, 190),
        (30, 110, 170),
        (200, 60, 110),
        (90, 170, 80),
    ];
    for row in 0_u8..3 {
        for (n, (r, g, b)) in posters.iter().enumerate() {
            #[allow(clippy::cast_precision_loss, reason = "a few posters")]
            let x = art.left() - 20.0 + n as f32 * 58.0 + f32::from(row) * 19.0;
            let y = art.top() + 8.0 + f32::from(row) * 98.0;
            let poster =
                Rect::from_min_size(Pos2::new(x, y), vec2(52.0, 90.0)).intersect(art.shrink(1.0));
            if poster.is_positive() {
                ui.painter()
                    .rect_filled(poster, 6.0, Color32::from_rgb(*r, *g, *b));
            }
        }
    }
    ui.painter()
        .rect_filled(art, 18.0, Color32::from_black_alpha(110));
    wordmark(
        ui,
        art.shrink2(vec2(30.0, 80.0)),
        Color32::WHITE,
        logo.glyph,
    );
}

/// The splash: the logo over the badge and the greeting.
fn splash(ui: &egui::Ui, logo: Logo, splash: Rect, theme: Theme) {
    card(ui, splash, Color32::from_rgb(24, 26, 32), theme);
    for row in 0_u8..4 {
        for col in 0_u8..6 {
            let at = splash.min + vec2(f32::from(col) * 62.0 - 10.0, f32::from(row) * 90.0 - 20.0);
            let wall = Rect::from_min_size(at, vec2(54.0, 82.0)).intersect(splash.shrink(1.0));
            if wall.is_positive() {
                ui.painter()
                    .rect_filled(wall, 6.0, Color32::from_gray(34 + 6 * ((row + col) % 3)));
            }
        }
    }
    let mark = Rect::from_center_size(splash.center() - vec2(0.0, 70.0), vec2(220.0, 74.0));
    wordmark(ui, mark, Color32::WHITE, logo.glyph);
    ui.painter().circle(
        splash.center() + vec2(0.0, 18.0),
        26.0,
        Color32::from_rgb(52, 56, 70),
        Stroke::new(1.0, Color32::from_white_alpha(50)),
    );
    say(
        ui,
        splash.center() + vec2(0.0, 64.0),
        Align2::CENTER_CENTER,
        "Welcome back",
        inter_bold(20.0),
        DARK.text,
    );
    say(
        ui,
        splash.center() + vec2(0.0, 92.0),
        Align2::CENTER_CENTER,
        "Loading your library…",
        inter(13.0),
        DARK.muted,
    );
}

/// The app icon's row; the icons themselves go in after drawing.
fn icon_row(ui: &egui::Ui, theme: Theme) {
    section(
        ui,
        2310.0,
        "App icon",
        "Shown at its real pixels; icon.ico holds 16 to 256",
        theme,
    );
    card(
        ui,
        Rect::from_min_max(Pos2::new(M, 2335.0), Pos2::new(W - M, H - 40.0)),
        theme.card,
        theme,
    );
    let mut x = ICON_ROW.x;
    for size in ICONS {
        #[allow(clippy::cast_precision_loss, reason = "an icon's side")]
        let points = size as f32 / SCALE;
        say(
            ui,
            Pos2::new(x + points * 0.5, ICON_ROW.y + 14.0),
            Align2::CENTER_TOP,
            &format!("{size} px"),
            inter(13.0),
            theme.muted,
        );
        x += points + 44.0;
    }
}
