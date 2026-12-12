//! Word-shape previews for [`VaultKeyField`](../../ui/components/vault-key-field.slint).
//!
//! The blurred state never draws legible glyphs: each word is a rounded bar sized to
//! its measured width, with real gaps between words. A light blur softens bar edges only.

use std::sync::OnceLock;

use fontdue::{Font, FontSettings};
use image::{Rgba, RgbaImage};
use slint::{Image, SharedPixelBuffer};

use crate::shell_fonts::UI_FONT_TTF;

const FONT_SIZE: f32 = 13.0;
const RENDER_SCALE: f32 = 2.0;
const WORD_GAP_PX: f32 = 10.0;
const PAD_X: f32 = 8.0;
const PAD_Y: f32 = 6.0;
/// Soft edge blur as a fraction of bar height (scales with font size / DPI).
const EDGE_BLUR_SIGMA_FRAC: f32 = 0.35;

static UI_FONT: OnceLock<Font> = OnceLock::new();

fn font() -> &'static Font {
    UI_FONT.get_or_init(|| Font::from_bytes(UI_FONT_TTF, FontSettings::default()).expect("ui font"))
}

/// Builds a Slint image of `phrase` as separated word bars (no plain glyphs).
pub fn blur_image_for_phrase(phrase: &str) -> Image {
    let img = word_shape_preview_rgba(phrase);
    if img.width() == 0 || img.height() == 0 {
        return Image::default();
    }
    let buffer = SharedPixelBuffer::clone_from_slice(img.as_raw(), img.width(), img.height());
    Image::from_rgba8(buffer)
}

/// RGBA preview used in tests and for the Slint `blur-preview` image.
pub fn word_shape_preview_rgba(phrase: &str) -> RgbaImage {
    let trimmed = phrase.trim();
    if trimmed.is_empty() {
        return RgbaImage::new(0, 0);
    }
    let scale = RENDER_SCALE;
    let size = FONT_SIZE * scale;
    let pad_x = PAD_X * scale;
    let pad_y = PAD_Y * scale;
    let gap = WORD_GAP_PX * scale;
    let bar_h = (FONT_SIZE * scale * 0.72).max(6.0);
    let edge_sigma = bar_h * EDGE_BLUR_SIGMA_FRAC;

    let words: Vec<&str> = trimmed.split_whitespace().collect();
    let mut placements = Vec::new();
    let mut content_w = 0f32;
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            content_w += gap;
        }
        let ox = content_w;
        let word_w = word_advance_width(word, size);
        content_w += word_w;
        placements.push((ox, word_w));
    }

    let width = (content_w + 2.0 * pad_x).ceil() as u32;
    let height = (bar_h + 2.0 * pad_y).ceil() as u32;
    let mut img = RgbaImage::new(width.max(1), height.max(1));

    let bar_top = pad_y + (height as f32 - 2.0 * pad_y - bar_h) / 2.0;
    let fill = Rgba([0xf4, 0xf4, 0xf6, 0xff]);

    for (ox, word_w) in placements {
        let x0 = pad_x + ox;
        draw_word_bar(&mut img, x0, bar_top, word_w, bar_h, fill);
    }

    if edge_sigma > 0.5 {
        gaussian_blur_rgba(&mut img, edge_sigma);
    }

    img
}

fn word_advance_width(word: &str, size: f32) -> f32 {
    let mut w = 0f32;
    for ch in word.chars() {
        let (metrics, _) = font().rasterize(ch, size);
        w += metrics.advance_width;
    }
    w.max(size * 0.35)
}

fn draw_word_bar(img: &mut RgbaImage, x: f32, y: f32, width: f32, height: f32, color: Rgba<u8>) {
    let radius = (height / 2.0).min(width / 2.0);
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let x1 = (x + width).ceil() as i32;
    let y1 = (y + height).ceil() as i32;
    let w = img.width() as i32;
    let h = img.height() as i32;
    for py in y0..y1 {
        if py < 0 || py >= h {
            continue;
        }
        for px in x0..x1 {
            if px < 0 || px >= w {
                continue;
            }
            let fx = px as f32 + 0.5;
            let fy = py as f32 + 0.5;
            let a = capsule_alpha(
                fx,
                fy,
                x + radius,
                y + height / 2.0,
                width - 2.0 * radius,
                radius,
            );
            if a <= 0.0 {
                continue;
            }
            let mut out = color;
            out[3] = (a * color[3] as f32).round() as u8;
            img.put_pixel(px as u32, py as u32, out);
        }
    }
}

/// Alpha for a horizontal capsule (stadium) shape.
fn capsule_alpha(px: f32, py: f32, cx: f32, cy: f32, straight_len: f32, radius: f32) -> f32 {
    if straight_len <= 0.0 {
        let dx = px - cx;
        let dy = py - cy;
        let d = (dx * dx + dy * dy).sqrt();
        return smoothstep(radius + 0.75, radius - 0.75, d);
    }
    let half = straight_len / 2.0;
    let left = cx - half;
    let right = cx + half;
    let dx = if px < left {
        px - left
    } else if px > right {
        px - right
    } else {
        0.0
    };
    let dy = py - cy;
    let d = (dx * dx + dy * dy).sqrt();
    smoothstep(radius + 0.75, radius - 0.75, d)
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    if edge0 == edge1 {
        return if x <= edge1 { 1.0 } else { 0.0 };
    }
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
fn sharp_glyph_preview_rgba(phrase: &str) -> RgbaImage {
    let trimmed = phrase.trim();
    let scale = RENDER_SCALE;
    let size = FONT_SIZE * scale;
    let pad_x = PAD_X * scale;
    let pad_y = PAD_Y * scale;
    let gap = WORD_GAP_PX * scale;
    let words: Vec<&str> = trimmed.split_whitespace().collect();
    let mut content_w = 0f32;
    let mut max_h = 0f32;
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            content_w += gap;
        }
        let mut x_cursor = 0f32;
        for ch in word.chars() {
            let (metrics, _) = font().rasterize(ch, size);
            x_cursor += metrics.advance_width;
            max_h = max_h.max(metrics.height as f32);
        }
        content_w += x_cursor;
    }
    let width = (content_w + 2.0 * pad_x).ceil() as u32;
    let height = (max_h + 2.0 * pad_y).ceil() as u32;
    let mut img = RgbaImage::new(width.max(1), height.max(1));
    let mut ox = pad_x;
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            ox += gap;
        }
        let mut x_cursor = 0f32;
        for ch in word.chars() {
            let (metrics, bitmap) = font().rasterize(ch, size);
            let base_y = pad_y + (max_h - metrics.height as f32) / 2.0;
            for (idx, cov) in bitmap.iter().enumerate() {
                if *cov == 0 {
                    continue;
                }
                let px = idx % metrics.width;
                let py = idx / metrics.width;
                let x = (ox + x_cursor) as i32 + px as i32;
                let y = base_y as i32 + py as i32;
                if x < 0 || y < 0 {
                    continue;
                }
                let (x, y) = (x as u32, y as u32);
                if x >= width || y >= height {
                    continue;
                }
                let a = *cov;
                img.put_pixel(x, y, Rgba([0xf4, 0xf4, 0xf6, a]));
            }
            x_cursor += metrics.advance_width;
        }
        ox += x_cursor;
    }
    img
}

#[cfg(test)]
fn count_word_blobs_along_midline(img: &RgbaImage, min_gap_px: u32) -> usize {
    if img.height() == 0 || img.width() == 0 {
        return 0;
    }
    let y = img.height() / 2;
    let mut blobs = 0usize;
    let mut in_blob = false;
    let mut transparent_run = 0u32;
    for x in 0..img.width() {
        let a = img.get_pixel(x, y).0[3];
        if a > 40 {
            if !in_blob && (blobs == 0 || transparent_run >= min_gap_px) {
                blobs += 1;
                in_blob = true;
            }
            transparent_run = 0;
        } else {
            in_blob = false;
            transparent_run = transparent_run.saturating_add(1);
        }
    }
    blobs
}

#[cfg(test)]
fn crop_rgba(img: &RgbaImage, w: u32, h: u32) -> RgbaImage {
    let mut out = RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            out.put_pixel(x, y, *img.get_pixel(x, y));
        }
    }
    out
}

#[cfg(test)]
fn mean_abs_diff(a: &RgbaImage, b: &RgbaImage) -> f32 {
    if a.width() != b.width() || a.height() != b.height() {
        return f32::MAX;
    }
    let mut sum = 0f64;
    let n = (a.width() * a.height()) as f64;
    for y in 0..a.height() {
        for x in 0..a.width() {
            let pa = a.get_pixel(x, y).0;
            let pb = b.get_pixel(x, y).0;
            for c in 0..4 {
                sum += (pa[c] as i32 - pb[c] as i32).unsigned_abs() as f64;
            }
        }
    }
    (sum / (n * 4.0)) as f32
}

fn gaussian_blur_rgba(img: &mut RgbaImage, sigma: f32) {
    if sigma <= 0.05 {
        return;
    }
    let radius = (sigma * 3.0).ceil() as i32;
    let kernel = gaussian_kernel(radius, sigma);
    let src = img.clone();
    blur_pass_horizontal(&src, img, &kernel);
    let mid = img.clone();
    blur_pass_vertical(&mid, img, &kernel);
}

fn gaussian_kernel(radius: i32, sigma: f32) -> Vec<f32> {
    let len = (2 * radius + 1) as usize;
    let mut k = Vec::with_capacity(len);
    let mut sum = 0.0f32;
    for i in 0..len {
        let x = i as f32 - radius as f32;
        let v = (-x * x / (2.0 * sigma * sigma)).exp();
        k.push(v);
        sum += v;
    }
    for v in &mut k {
        *v /= sum;
    }
    k
}

fn blur_pass_horizontal(src: &RgbaImage, dst: &mut RgbaImage, kernel: &[f32]) {
    let radius = (kernel.len() / 2) as i32;
    let (w, h) = (src.width() as i32, src.height() as i32);
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0.0f32; 4];
            for (ki, &kw) in kernel.iter().enumerate() {
                let ox = ki as i32 - radius;
                let sx = (x + ox).clamp(0, w - 1) as u32;
                let p = src.get_pixel(sx, y as u32).0;
                for c in 0..4 {
                    acc[c] += p[c] as f32 * kw;
                }
            }
            dst.put_pixel(
                x as u32,
                y as u32,
                Rgba([
                    acc[0].round() as u8,
                    acc[1].round() as u8,
                    acc[2].round() as u8,
                    acc[3].round() as u8,
                ]),
            );
        }
    }
}

fn blur_pass_vertical(src: &RgbaImage, dst: &mut RgbaImage, kernel: &[f32]) {
    let radius = (kernel.len() / 2) as i32;
    let (w, h) = (src.width() as i32, src.height() as i32);
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0.0f32; 4];
            for (ki, &kw) in kernel.iter().enumerate() {
                let oy = ki as i32 - radius;
                let sy = (y + oy).clamp(0, h - 1) as u32;
                let p = src.get_pixel(x as u32, sy).0;
                for c in 0..4 {
                    acc[c] += p[c] as f32 * kw;
                }
            }
            dst.put_pixel(
                x as u32,
                y as u32,
                Rgba([
                    acc[0].round() as u8,
                    acc[1].round() as u8,
                    acc[2].round() as u8,
                    acc[3].round() as u8,
                ]),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_phrase_yields_empty_image() {
        let img = word_shape_preview_rgba("");
        assert_eq!(img.width(), 0);
        assert_eq!(blur_image_for_phrase("").size().width, 0);
    }

    #[test]
    fn twelve_words_form_twelve_separated_blobs() {
        let phrase = (1..=12)
            .map(|n| format!("w{n:02}"))
            .collect::<Vec<_>>()
            .join(" ");
        let img = word_shape_preview_rgba(&phrase);
        let blobs = count_word_blobs_along_midline(&img, (WORD_GAP_PX * RENDER_SCALE * 0.4) as u32);
        assert_eq!(
            blobs, 12,
            "expected 12 word bars with visible gaps; saw {blobs}"
        );
    }

    /// The blurred preview must not be a sharp glyph render (no plain letterforms).
    #[test]
    fn blurred_preview_is_not_sharp_glyphs() {
        let phrase = "river lantern copper meadow harbor oak pine cedar birch maple willow aspen";
        let bars = word_shape_preview_rgba(phrase);
        let sharp = sharp_glyph_preview_rgba(phrase);
        let compare_w = bars.width().min(sharp.width());
        let compare_h = bars.height().min(sharp.height());
        let bars = crop_rgba(&bars, compare_w, compare_h);
        let sharp = crop_rgba(&sharp, compare_w, compare_h);
        let mad = mean_abs_diff(&bars, &sharp);
        assert!(
            mad > 12.0,
            "preview too close to sharp glyphs (mean abs diff {mad}); letterforms may be readable"
        );
    }

    #[test]
    fn bar_width_tracks_word_length() {
        let short = word_shape_preview_rgba("ace");
        let long = word_shape_preview_rgba("understanding");
        assert!(
            long.width() > short.width(),
            "longer word bar should be wider"
        );
    }
}
