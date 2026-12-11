//! The Lalia icon, drawn in code so the app icon, the tray states and the
//! overlay all share one geometry: a λ (from λαλιά) speaking one sound wave,
//! white on a black rounded tile. `packaging/lalia.svg` is the same drawing as a file.

use tiny_skia::{Color, FillRule, LineCap, Paint, PathBuilder, Pixmap, Stroke, Transform};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconState {
    /// Ready, waiting for the hotkey.
    Idle,
    /// Microphone open, words streaming.
    Listening,
    /// Connecting or finishing a session.
    Busy,
    /// Dictation switched off.
    Paused,
    /// Needs attention (no API key, last session failed).
    Attention,
}

/// Ink and paper: the whole identity is black and white.
pub const INK: (u8, u8, u8) = (0x0A, 0x0A, 0x0A);
pub const PAPER: (u8, u8, u8) = (0xFA, 0xFA, 0xFA);

fn rgb((r, g, b): (u8, u8, u8), alpha: f32) -> Color {
    Color::from_rgba8(r, g, b, (alpha.clamp(0.0, 1.0) * 255.0).round() as u8)
}

fn paint(c: (u8, u8, u8), alpha: f32) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color(rgb(c, alpha));
    paint.anti_alias = true;
    paint
}

/// (tile, glyph) colours for a state.
fn palette(state: IconState) -> ((u8, u8, u8), (u8, u8, u8)) {
    match state {
        IconState::Idle | IconState::Attention | IconState::Paused => (INK, PAPER),
        // Listening inverts the tile: unmistakable, still monochrome.
        IconState::Listening => (PAPER, INK),
        IconState::Busy => ((0x3A, 0x3A, 0x3A), PAPER),
    }
}

fn rounded_rect(pb: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, r: f32) {
    // Cubic corners with k≈0.55 approximate a circle; a slightly larger k
    // gives the softer "squircle" look of modern app icons.
    let k = 0.62 * r;
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
}

/// Arc around (cx, cy) of radius r from angle a0 to a1 (radians, y down).
fn arc(pb: &mut PathBuilder, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) {
    let segs = 4;
    let step = (a1 - a0) / segs as f32;
    let k = 4.0 / 3.0 * (step / 4.0).tan();
    pb.move_to(cx + r * a0.cos(), cy + r * a0.sin());
    for i in 0..segs {
        let t0 = a0 + step * i as f32;
        let t1 = t0 + step;
        let (s0, c0) = t0.sin_cos();
        let (s1, c1) = t1.sin_cos();
        pb.cubic_to(
            cx + r * (c0 - k * s0),
            cy + r * (s0 + k * c0),
            cx + r * (c1 + k * s1),
            cy + r * (s1 - k * c1),
            cx + r * c1,
            cy + r * s1,
        );
    }
}

// Glyph geometry in unit coordinates (keep in step with packaging/lalia.svg).
/// The λ: a long stroke falling to the right, a short leg from its middle.
const LONG: [(f32, f32); 2] = [(0.315, 0.255), (0.565, 0.745)];
const SHORT: [(f32, f32); 2] = [(0.440, 0.500), (0.300, 0.745)];
/// One sound wave leaving the λ.
const WAVE_C: (f32, f32) = (0.490, 0.500);
const WAVE_R: f32 = 0.225;
const WAVE_SPAN: f32 = 38.0; // degrees each side of horizontal

fn lambda_path(s: f32) -> tiny_skia::Path {
    let mut pb = PathBuilder::new();
    for [a, b] in [LONG, SHORT] {
        pb.move_to(a.0 * s, a.1 * s);
        pb.line_to(b.0 * s, b.1 * s);
    }
    pb.finish().expect("lambda path")
}

fn stroke(width: f32) -> Stroke {
    Stroke {
        width,
        line_cap: LineCap::Round,
        line_join: tiny_skia::LineJoin::Round,
        ..Stroke::default()
    }
}

/// Render the icon at `size`×`size` pixels.
pub fn render(size: u32, state: IconState) -> Pixmap {
    let mut pm = Pixmap::new(size, size).expect("icon size");
    let s = size as f32;
    // Tray sizes fill the square and use heavier strokes to stay crisp.
    let inset = if size <= 32 { 0.0 } else { 0.04 * s };
    let weight = if size <= 24 {
        0.115
    } else if size <= 48 {
        0.095
    } else {
        0.078
    };
    let (tile_c, glyph_c) = palette(state);

    let mut pb = PathBuilder::new();
    let side = s - 2.0 * inset;
    rounded_rect(&mut pb, inset, inset, side, side, side * 0.235);
    let tile = pb.finish().expect("tile path");
    pm.fill_path(
        &tile,
        &paint(tile_c, 1.0),
        FillRule::Winding,
        Transform::identity(),
        None,
    );
    // A hairline edge keeps the black tile defined on dark backgrounds.
    if size > 32 && tile_c == INK {
        pm.stroke_path(
            &tile,
            &paint(PAPER, 0.10),
            &Stroke {
                width: (s / 256.0).max(1.0),
                ..Stroke::default()
            },
            Transform::identity(),
            None,
        );
    }

    let glyph_alpha = if state == IconState::Paused {
        0.45
    } else {
        1.0
    };
    pm.stroke_path(
        &lambda_path(s),
        &paint(glyph_c, glyph_alpha),
        &stroke(weight * s),
        Transform::identity(),
        None,
    );

    if state == IconState::Paused {
        // Pause bars where the wave would be.
        for x in [0.660, 0.745] {
            let mut pb = PathBuilder::new();
            pb.move_to(x * s, 0.41 * s);
            pb.line_to(x * s, 0.59 * s);
            if let Some(path) = pb.finish() {
                pm.stroke_path(
                    &path,
                    &paint(glyph_c, 1.0),
                    &stroke(weight * 0.85 * s),
                    Transform::identity(),
                    None,
                );
            }
        }
    } else if state != IconState::Attention {
        let span = WAVE_SPAN.to_radians();
        let mut pb = PathBuilder::new();
        arc(&mut pb, WAVE_C.0 * s, WAVE_C.1 * s, WAVE_R * s, -span, span);
        if let Some(path) = pb.finish() {
            pm.stroke_path(
                &path,
                &paint(glyph_c, 1.0),
                &stroke(weight * s),
                Transform::identity(),
                None,
            );
        }
    }

    if state == IconState::Attention {
        // A solid dot where the wave would be: "Lalia has something to say".
        let r = 0.085 * s;
        let (cx, cy) = (0.705 * s, 0.50 * s);
        if let Some(dot) = PathBuilder::from_circle(cx, cy, r) {
            pm.fill_path(
                &dot,
                &paint(glyph_c, 1.0),
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }
    pm
}

/// Unpremultiplied RGBA bytes (for egui / PNG).
pub fn rgba(pm: &Pixmap) -> Vec<u8> {
    let mut out = Vec::with_capacity(pm.data().len());
    for px in pm.pixels() {
        let c = px.demultiply();
        out.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    out
}

/// ARGB32 in network byte order, as StatusNotifierItem wants.
#[cfg(unix)]
pub fn argb(pm: &Pixmap) -> Vec<u8> {
    let mut out = rgba(pm);
    for px in out.as_chunks_mut::<4>().0 {
        px.rotate_right(1);
    }
    out
}

/// The icon as a Windows `.ico`: 16–64 px as 32-bit bitmaps (understood by
/// every tool that reads icons) and 256 px as PNG.
pub fn ico() -> anyhow::Result<Vec<u8>> {
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 256];
    let mut images: Vec<Vec<u8>> = Vec::new();
    for &size in &sizes {
        let pm = render(size, IconState::Idle);
        if size == 256 {
            images.push(pm.encode_png()?);
            continue;
        }
        // BITMAPINFOHEADER (height counts the colour rows plus the mask rows),
        // bottom-up straight-alpha BGRA, then a 1-bit mask padded to 32 bits.
        let mut dib = Vec::new();
        dib.extend_from_slice(&40u32.to_le_bytes());
        dib.extend_from_slice(&(size as i32).to_le_bytes());
        dib.extend_from_slice(&(size as i32 * 2).to_le_bytes());
        dib.extend_from_slice(&1u16.to_le_bytes());
        dib.extend_from_slice(&32u16.to_le_bytes());
        dib.extend_from_slice(&[0u8; 24]);
        let rgba = rgba(&pm);
        for row in rgba.chunks_exact(size as usize * 4).rev() {
            for px in row.as_chunks::<4>().0 {
                dib.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
            }
        }
        let mask_row = (size as usize).div_ceil(32) * 4;
        dib.resize(dib.len() + mask_row * size as usize, 0);
        images.push(dib);
    }
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]); // reserved, type 1 = icon
    out.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len();
    for (&size, image) in sizes.iter().zip(&images) {
        let dim = if size >= 256 { 0 } else { size as u8 };
        out.extend_from_slice(&[dim, dim, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        out.extend_from_slice(&(image.len() as u32).to_le_bytes());
        out.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += image.len();
    }
    for image in images {
        out.extend_from_slice(&image);
    }
    Ok(out)
}

/// Write PNGs of every state (used by packaging and for previews).
pub fn export(dir: &std::path::Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(dir)?;
    for size in [16u32, 22, 24, 32, 48, 64, 128, 256, 512] {
        render(size, IconState::Idle).save_png(dir.join(format!("lalia-{size}.png")))?;
    }
    std::fs::write(dir.join("lalia.ico"), ico()?)?;
    for (name, st) in [
        ("idle", IconState::Idle),
        ("listening", IconState::Listening),
        ("busy", IconState::Busy),
        ("paused", IconState::Paused),
        ("attention", IconState::Attention),
    ] {
        for size in [22u32, 128] {
            render(size, st).save_png(dir.join(format!("state-{name}-{size}.png")))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_every_state_and_size() {
        for st in [
            IconState::Idle,
            IconState::Listening,
            IconState::Busy,
            IconState::Paused,
            IconState::Attention,
        ] {
            for size in [16, 22, 64, 256] {
                let pm = render(size, st);
                assert_eq!(pm.width(), size);
                // The centre of the tile is opaque.
                let c = pm.pixel(size / 2, size / 2).unwrap();
                assert_eq!(c.alpha(), 255);
            }
        }
    }

    #[test]
    fn ico_directory_is_consistent() {
        let ico = ico().unwrap();
        assert_eq!(&ico[0..4], &[0, 0, 1, 0]);
        let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
        assert_eq!(count, 8);
        let mut end = 6 + 16 * count;
        for i in 0..count {
            let e = &ico[6 + 16 * i..22 + 16 * i];
            let len = u32::from_le_bytes(e[8..12].try_into().unwrap()) as usize;
            let offset = u32::from_le_bytes(e[12..16].try_into().unwrap()) as usize;
            assert_eq!(offset, end, "entry {i} follows the previous image");
            end += len;
        }
        assert_eq!(end, ico.len());
        // The last image (256 px) is a PNG.
        let last = &ico[6 + 16 * (count - 1)..];
        let offset = u32::from_le_bytes(last[12..16].try_into().unwrap()) as usize;
        assert_eq!(&ico[offset..offset + 4], b"\x89PNG");
    }

    #[cfg(unix)]
    #[test]
    fn argb_is_rotated_rgba() {
        let pm = render(16, IconState::Idle);
        let a = rgba(&pm);
        let b = argb(&pm);
        assert_eq!(b[0], a[3]);
        assert_eq!(b[1], a[0]);
    }
}
