//! What is done to a rendered picture before it ships: corners cut, sizes
//! scaled, a Windows icon file.

use image::RgbaImage;
use image::imageops::{self, FilterType};

/// Makes everything outside a rounded square with corners of `corner` (a
/// part of the side) see-through, smoothly over one pixel: an app icon's
/// tile.
pub(crate) fn see_through_corners(image: &mut RgbaImage, corner: f32) {
    #[allow(clippy::cast_precision_loss, reason = "a picture's side")]
    let side = image.width() as f32;
    let r = side * corner;
    let half = side * 0.5;
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        #[allow(clippy::cast_precision_loss, reason = "pixel coordinates")]
        let (px, py) = (x as f32 + 0.5 - half, y as f32 + 0.5 - half);
        let (qx, qy) = (px.abs() - (half - r), py.abs() - (half - r));
        let outside = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r;
        let cover = (0.5 - outside).clamp(0.0, 1.0);
        pixel.0[3] = to_u8(f32::from(pixel.0[3]) * cover);
    }
}

/// `image` scaled to `width` by `height`.
pub(crate) fn scaled(image: &RgbaImage, width: u32, height: u32) -> RgbaImage {
    imageops::resize(image, width, height, FilterType::Lanczos3)
}

/// A Windows `.ico` holding `images` — each a size and its PNG.
pub(crate) fn ico_file(images: &[(u32, Vec<u8>)]) -> Result<Vec<u8>, String> {
    let count = u16::try_from(images.len()).map_err(|_| "too many icon sizes")?;
    let mut file = Vec::new();
    file.extend_from_slice(&[0, 0, 1, 0]);
    file.extend_from_slice(&count.to_le_bytes());
    let mut offset = 6 + 16 * u32::from(count);
    for (size, png) in images {
        // 256 is written as 0.
        let edge = u8::try_from(*size).unwrap_or(0);
        file.extend_from_slice(&[edge, edge, 0, 0]);
        file.extend_from_slice(&1_u16.to_le_bytes());
        file.extend_from_slice(&32_u16.to_le_bytes());
        let length = u32::try_from(png.len()).map_err(|_| "an icon size too large")?;
        file.extend_from_slice(&length.to_le_bytes());
        file.extend_from_slice(&offset.to_le_bytes());
        offset += length;
    }
    for (_, png) in images {
        file.extend_from_slice(png);
    }
    Ok(file)
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to a byte first"
)]
fn to_u8(value: f32) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_icon_file_lists_each_size_where_its_picture_is() {
        let file = ico_file(&[(256, vec![1, 2, 3]), (16, vec![4])]).unwrap_or_default();
        assert_eq!(&file[..6], &[0, 0, 1, 0, 2, 0]);
        // 256 is written as 0; the first picture starts after both entries.
        assert_eq!(file[6], 0);
        assert_eq!(
            u32::from_le_bytes([file[18], file[19], file[20], file[21]]),
            6 + 32
        );
        assert_eq!(file[22], 16);
        assert_eq!(&file[38..], &[1, 2, 3, 4]);
    }

    #[test]
    fn corners_go_see_through_and_the_middle_stays() {
        let mut image = RgbaImage::from_pixel(64, 64, image::Rgba([9, 9, 9, 255]));
        see_through_corners(&mut image, 0.22);
        assert_eq!(image.get_pixel(0, 0).0[3], 0);
        assert_eq!(image.get_pixel(32, 32).0[3], 255);
        assert_eq!(image.get_pixel(32, 0).0[3], 255);
    }
}
