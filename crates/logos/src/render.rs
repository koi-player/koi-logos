//! Rendering a logo's package: each picture drawn by `koi-brand` in a
//! headless egui frame, painted with the real glass by koi-glass's
//! offscreen renderer.

use std::path::Path;

use egui::{Color32, FontDefinitions, FontFamily, Mesh, Pos2, Rect, Vec2, vec2};
use egui_kittest::Harness;
use image::RgbaImage;
use koi_brand::colour::{BEAM, DAY, DUSK, NIGHT};
use koi_brand::{Logo, fonts, lockup, tile, wordmark};
use koi_glass::offscreen::GlowRenderer;

use crate::{picture, sheet};

/// Pixels a point: every picture is drawn this much larger than it ships.
const SCALE: f32 = 4.0;
/// The icon, in points (1024 pixels drawn).
const ICON: f32 = 256.0;
/// The icon sizes scaled from the drawn one, and those the `.ico` holds.
const ICON_SIZES: [u32; 8] = [512, 256, 128, 64, 48, 32, 24, 16];
/// The wordmark's and the lockup's boxes, in points.
const WORDMARK: Vec2 = vec2(640.0, 260.0);
const LOCKUP: Vec2 = vec2(640.0, 340.0);
/// The catalogue thumbnail, in points: 16:9, as Jellyfin's plugin
/// catalogue shows its plugins.
const CATALOG: Vec2 = vec2(640.0, 360.0);

/// Renders `logo`'s package into `folder`. Returns how many pictures it made.
pub(crate) fn package(logo: Logo, folder: &Path) -> Result<usize, String> {
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let mut made = 0;
    let mut save = |image: &RgbaImage, name: &str| -> Result<(), String> {
        image
            .save(folder.join(name))
            .map_err(|e| format!("{name}: {e}"))?;
        made += 1;
        Ok(())
    };

    // The app icon: the tile, its corners see-through, and every size.
    let mut icon = draw(Vec2::splat(ICON), Color32::TRANSPARENT, move |ui, rect| {
        tile(ui, rect, logo);
    })?;
    picture::see_through_corners(&mut icon, koi_brand::TILE_CORNER);
    save(&icon, "icon-1024.png")?;
    let mut ico = Vec::new();
    for size in ICON_SIZES {
        let small = picture::scaled(&icon, size, size);
        save(&small, &format!("icon-{size}.png"))?;
        if size <= 256 {
            let mut png = Vec::new();
            small
                .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
                .map_err(|e| format!("icon-{size}: {e}"))?;
            ico.push((size, png));
        }
    }
    std::fs::write(folder.join("icon.ico"), picture::ico_file(&ico)?)
        .map_err(|e| format!("icon.ico: {e}"))?;

    // The wordmark, on the night and on the day.
    for (name, page, ink) in [("dark", NIGHT, Color32::WHITE), ("light", DAY, DUSK)] {
        let word = draw(WORDMARK, page, move |ui, rect| {
            wordmark(ui, rect.shrink(16.0), ink, logo.glyph);
        })?;
        save(&word, &format!("wordmark-{name}-2560.png"))?;
        save(
            &picture::scaled(&word, 1280, 520),
            &format!("wordmark-{name}-1280.png"),
        )?;
        if logo.word.is_some() {
            let lock = draw(LOCKUP, page, move |ui, rect| {
                lockup(ui, rect.shrink(16.0), logo, ink);
            })?;
            save(&lock, &format!("lockup-{name}-2560.png"))?;
            save(
                &picture::scaled(&lock, 1280, 680),
                &format!("lockup-{name}-1280.png"),
            )?;
        }
    }

    // The plugin catalogue's thumbnail: the lockup on the night, under a
    // glow of the beam's colours.
    if logo.catalog {
        let thumb = draw(CATALOG, NIGHT, move |ui, rect| {
            glow(ui, rect);
            let room = Rect::from_center_size(
                rect.center(),
                vec2(rect.width() * 0.66, rect.height() * 0.62),
            );
            lockup(ui, room, logo, Color32::WHITE);
        })?;
        save(&picture::scaled(&thumb, 1280, 720), "catalog-1280x720.png")?;
        save(&picture::scaled(&thumb, 640, 360), "catalog-640x360.png")?;
    }

    // The brand sheet, on the night and on the day.
    if logo.sheet {
        let [dark, light] = sheet::sheets(logo, &icon)?;
        save(&dark, "brand-sheet-dark.png")?;
        save(&light, "brand-sheet-light.png")?;
    }
    // And the `.ico`.
    Ok(made + 1)
}

/// One picture `size` points large on `page`, drawn by `paint` into the
/// whole of it, at [`SCALE`] pixels a point.
fn draw(
    size: Vec2,
    page: Color32,
    paint: impl Fn(&egui::Ui, Rect) + 'static,
) -> Result<RgbaImage, String> {
    draw_at(size, SCALE, page, paint)
}

/// [`draw`], at `scale` pixels a point.
pub(crate) fn draw_at(
    size: Vec2,
    scale: f32,
    page: Color32,
    paint: impl Fn(&egui::Ui, Rect) + 'static,
) -> Result<RgbaImage, String> {
    let mut frames = 0_u32;
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(scale)
        .renderer(GlowRenderer::new(page))
        .build_ui(move |ui| {
            frames += 1;
            // The typefaces take effect from the next frame on; the first
            // only sets them.
            if frames == 1 {
                ui.ctx().set_fonts(logo_fonts());
                return;
            }
            let rect = Rect::from_min_size(Pos2::ZERO, size);
            ui.painter().rect_filled(rect, 0.0, page);
            paint(ui, rect);
        });
    // A few frames: the fonts, then the drawing, then the glass reading the
    // frame it was drawn over.
    harness.run_steps(4);
    harness.render()
}

/// Only the logos' typefaces, and Inter for anything egui draws itself.
fn logo_fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::empty();
    fonts::add(&mut fonts);
    // The brand sheet's running text.
    fonts.font_data.insert(
        sheet::BODY.to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(sheet::INTER_REGULAR)),
    );
    fonts.families.insert(
        FontFamily::Name(sheet::BODY.into()),
        vec![sheet::BODY.to_owned()],
    );
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts.families.insert(family, vec![fonts::LABEL.to_owned()]);
    }
    fonts
}

/// A soft glow of the beam's middle colour, fading out from a little above
/// the middle of `rect`.
fn glow(ui: &egui::Ui, rect: Rect) {
    const STEPS: u32 = 64;
    let centre = rect.center() - vec2(0.0, rect.height() * 0.06);
    let radius = vec2(rect.width() * 0.55, rect.height() * 0.62);
    let mut mesh = Mesh::default();
    mesh.colored_vertex(centre, BEAM[1].gamma_multiply(0.22));
    for n in 0..=STEPS {
        #[allow(clippy::cast_precision_loss, reason = "a few steps round")]
        let a = n as f32 / STEPS as f32 * std::f32::consts::TAU;
        let edge = centre + vec2(a.cos() * radius.x, a.sin() * radius.y);
        mesh.colored_vertex(edge, Color32::TRANSPARENT);
        if n > 0 {
            mesh.add_triangle(0, n, n + 1);
        }
    }
    // A second, wider and fainter, of the beam's indigo.
    let base = u32::try_from(mesh.vertices.len()).unwrap_or(0);
    mesh.colored_vertex(centre, BEAM[2].gamma_multiply(0.10));
    for n in 0..=STEPS {
        #[allow(clippy::cast_precision_loss, reason = "a few steps round")]
        let a = n as f32 / STEPS as f32 * std::f32::consts::TAU;
        let edge = centre + vec2(a.cos() * radius.x * 1.4, a.sin() * radius.y * 1.4);
        mesh.colored_vertex(edge, Color32::TRANSPARENT);
        if n > 0 {
            mesh.add_triangle(base, base + n, base + n + 1);
        }
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}
