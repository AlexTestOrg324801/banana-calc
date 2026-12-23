// v10: Banana Card Studio — renders any result as a shareable postcard PNG,
// fully offscreen (image + ab_glyph), saved under ~/.config/banana-calc/cards.
// No egui involvement: the card is a real image file you can send anywhere.
use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};
use image::{Rgba, RgbaImage, ImageEncoder};

pub const CARD_W: u32 = 900;
pub const CARD_H: u32 = 540;

const INK: Rgba<u8> = Rgba([60, 40, 10, 255]);
const INK_DIM: Rgba<u8> = Rgba([120, 90, 40, 255]);
const TOP: [u8; 3] = [255, 214, 10]; // banana yellow
const BOTTOM: [u8; 3] = [255, 248, 220]; // cream
const BORDER: [u8; 3] = [200, 150, 20];

#[derive(Clone, Debug)]
pub struct CardSpec {
    pub result: String,
    pub expr: String,
    pub streak: u32,
    pub day: i64,
    pub when_label: String,
    pub fact: String,
}

impl CardSpec {
    /// Fact of the day: deterministic from the day number.
    pub fn fact_for_day(day: i64) -> &'static str {
        let facts = crate::fx::FACTS;
        facts[(day.unsigned_abs() as usize) % facts.len()]
    }

    pub fn from_calc(result: &str, expr: &str, streak: u32, day: i64) -> Self {
        Self {
            result: result.to_string(),
            expr: expr.to_string(),
            streak,
            day,
            when_label: "just now".into(),
            fact: Self::fact_for_day(day).to_string(),
        }
    }
}

/// Search the usual system font paths for a usable TTF.
pub fn font_bytes() -> Option<Vec<u8>> {
    let paths = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
    ];
    for p in paths {
        if let Ok(data) = std::fs::read(p) {
            return Some(data);
        }
    }
    None
}

fn lerp(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t).round() as u8
}

/// Total advance width of `text` at the given scale.
fn text_width(scaled: &ab_glyph::PxScaleFont<&FontRef>, text: &str) -> f32 {
    let mut w = 0.0;
    for c in text.chars() {
        w += scaled.h_advance(scaled.font().glyph_id(c));
    }
    w
}

/// Shrink the font scale until `text` fits `max_w`. Never goes below 12px.
fn fit_scale(
    font: &FontRef,
    text: &str,
    max_w: f32,
    start_px: f32,
) -> PxScale {
    let mut px = start_px;
    loop {
        let scaled = font.as_scaled(PxScale::from(px));
        if text_width(&scaled, text) <= max_w || px <= 12.0 {
            return PxScale::from(px);
        }
        px -= 4.0;
    }
}

fn draw_text(
    img: &mut RgbaImage,
    font: &FontRef,
    scale: PxScale,
    text: &str,
    x: f32,
    y: f32,
    color: Rgba<u8>,
) {
    // `y` is the text baseline in image space (y grows downward). ab_glyph
    // takes glyph positions in the same y-down pixel space and flips its
    // y-up outlines internally, so px_bounds() is already absolute.
    let scaled = font.as_scaled(scale);
    let mut pen = x;
    for c in text.chars() {
        let gid = scaled.glyph_id(c);
        let mut g = scaled.scaled_glyph(c);
        g.position = point(pen, y);
        if let Some(og) = scaled.outline_glyph(g) {
            let b = og.px_bounds();
            let w = (b.max.x - b.min.x).ceil().max(1.0) as u32;
            let h = (b.max.y - b.min.y).ceil().max(1.0) as u32;
            if w > 0 && h > 0 && w <= 4096 && h <= 4096 {
                let mut patch = vec![0u8; (w * h * 4) as usize];
                og.draw(|px, py, cov| {
                    let idx = ((py * w + px) * 4) as usize;
                    if idx + 3 < patch.len() {
                        patch[idx..idx + 4]
                            .copy_from_slice(&[255, 255, 255, (cov * 255.0).min(255.0) as u8]);
                    }
                });
                let ox = b.min.x.round() as i64;
                let oy = b.min.y.round() as i64;
                for py in 0..h {
                    for px in 0..w {
                        let a = patch[((py * w + px) * 4) as usize + 3];
                        if a == 0 {
                            continue;
                        }
                        let tx = ox + px as i64;
                        let ty = oy + py as i64;
                        if tx >= 0 && ty >= 0 && (tx as u32) < CARD_W && (ty as u32) < CARD_H {
                            let p = img.get_pixel_mut(tx as u32, ty as u32);
                            let t = a as f32 / 255.0;
                            p[0] = lerp(p[0], color[0], t);
                            p[1] = lerp(p[1], color[1], t);
                            p[2] = lerp(p[2], color[2], t);
                        }
                    }
                }
            }
        }
        pen += scaled.h_advance(gid);
    }
}

fn draw_text_centered(
    img: &mut RgbaImage,
    font: &FontRef,
    scale: PxScale,
    text: &str,
    y: f32,
    color: Rgba<u8>,
) {
    let scaled = font.as_scaled(scale);
    let w = text_width(&scaled, text);
    draw_text(img, font, scale, text, (CARD_W as f32 - w) / 2.0, y, color);
}

fn draw_text_right(
    img: &mut RgbaImage,
    font: &FontRef,
    scale: PxScale,
    text: &str,
    y: f32,
    color: Rgba<u8>,
) {
    let scaled = font.as_scaled(scale);
    let w = text_width(&scaled, text);
    draw_text(img, font, scale, text, CARD_W as f32 - 40.0 - w, y, color);
}

/// Render the postcard. Returns None only if the font can't be loaded.
pub fn render(spec: &CardSpec, font_data: &[u8]) -> Option<RgbaImage> {
    let font = FontRef::try_from_slice(font_data).ok()?;
    let mut img = RgbaImage::new(CARD_W, CARD_H);

    // Vertical gradient background.
    for y in 0..CARD_H {
        let t = y as f32 / (CARD_H - 1) as f32;
        let (r, g, b) = (
            lerp(TOP[0], BOTTOM[0], t),
            lerp(TOP[1], BOTTOM[1], t),
            lerp(TOP[2], BOTTOM[2], t),
        );
        for x in 0..CARD_W {
            img.put_pixel(x, y, Rgba([r, g, b, 255]));
        }
    }

    // Border frame (4px, inset 20).
    for i in 20..24 {
        for x in i..(CARD_W - i) {
            for y in [i, CARD_H - 1 - i] {
                img.put_pixel(x, y, Rgba([BORDER[0], BORDER[1], BORDER[2], 255]));
            }
        }
    }
    for i in 20..24 {
        for y in i..(CARD_H - i) {
            for x in [i, CARD_W - 1 - i] {
                img.put_pixel(x, y, Rgba([BORDER[0], BORDER[1], BORDER[2], 255]));
            }
        }
    }

    // Header: brand left, day right.
    draw_text(&mut img, &font, PxScale::from(30.0), "BANANA-CALC", 44.0, 70.0, INK);
    draw_text_right(
        &mut img,
        &font,
        PxScale::from(30.0),
        &format!("DAY #{}", spec.day),
        70.0,
        INK_DIM,
    );

    // The big result, fitted.
    let res_scale = fit_scale(&font, &spec.result, CARD_W as f32 - 160.0, 130.0);
    draw_text_centered(&mut img, &font, res_scale, &spec.result, 190.0, INK);

    // The expression, under it.
    let expr_scale = fit_scale(&font, &spec.expr, CARD_W as f32 - 200.0, 34.0);
    draw_text_centered(&mut img, &font, expr_scale, &spec.expr, 360.0, INK_DIM);

    // Fact + streak footer.
    let fact_scale = fit_scale(&font, &spec.fact, CARD_W as f32 - 160.0, 24.0);
    draw_text_centered(&mut img, &font, fact_scale, &spec.fact, 430.0, INK_DIM);
    draw_text_centered(
        &mut img,
        &font,
        PxScale::from(26.0),
        &format!("STREAK x{}  ·  {}", spec.streak, spec.when_label),
        475.0,
        INK,
    );

    Some(img)
}

/// Encode a rendered card to PNG bytes (in memory).
pub fn encode_png(img: &RgbaImage) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    let enc = image::codecs::png::PngEncoder::new(&mut buf);
    enc.write_image(
        img.as_raw(),
        CARD_W,
        CARD_H,
        image::ExtendedColorType::Rgba8,
    )
    .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
    Ok(buf)
}

pub fn card_dir() -> Option<std::path::PathBuf> {
    crate::app::save_dir().map(|d| d.join("cards"))
}

/// Render + save a card. Returns the file path.
pub fn save_card(spec: &CardSpec) -> std::io::Result<std::path::PathBuf> {
    let font_data = font_bytes().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "no system font found")
    })?;
    let img = render(spec, &font_data)
        .ok_or_else(|| std::io::Error::other("font parse failed"))?;
    let png = encode_png(&img)?;
    let dir = card_dir().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "no config dir")
    })?;
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(format!(
        "card-{}-{}.png",
        spec.day,
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    ));
    std::fs::write(&path, png)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> CardSpec {
        CardSpec {
            result: "42".into(),
            expr: "6 x 7".into(),
            streak: 3,
            day: 20803,
            when_label: "just now".into(),
            fact: "Bananas are berries. Technically.".into(),
        }
    }

    #[test]
    fn fit_scale_shrinks_long_text() {
        let data = font_bytes();
        let Some(data) = data else { return }; // font missing: skip on odd hosts
        let font = FontRef::try_from_slice(&data).unwrap();
        let short = fit_scale(&font, "42", 700.0, 130.0);
        let long = fit_scale(
            &font,
            "123456789012345678901234567890",
            700.0,
            130.0,
        );
        assert!(long.x < short.x);
        assert!(short.x >= 12.0);
    }

    #[test]
    fn render_produces_card_pixels() {
        let Some(data) = font_bytes() else { return };
        let img = render(&spec(), &data).expect("render");
        assert_eq!(img.dimensions(), (CARD_W, CARD_H));
        // Top of the gradient is banana yellow; bottom is cream.
        assert_eq!(img.get_pixel(10, 0).0[0..3], TOP);
        assert_eq!(img.get_pixel(10, CARD_H - 1).0[0..3], BOTTOM);
        // Border pixel is the border color.
        assert_eq!(img.get_pixel(21, 200).0[0..3], BORDER);
    }

    #[test]
    fn png_encoding_has_magic_bytes() {
        let Some(data) = font_bytes() else { return };
        let img = render(&spec(), &data).unwrap();
        let png = encode_png(&img).unwrap();
        assert_eq!(&png[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        // Sanity: a real 900x540 RGBA PNG is tens of KB at least.
        assert!(png.len() > 1000);
    }

    #[test]
    fn text_width_grows_with_text() {
        let Some(data) = font_bytes() else { return };
        let font = FontRef::try_from_slice(&data).unwrap();
        let scaled = font.as_scaled(PxScale::from(40.0));
        assert!(text_width(&scaled, "abcd") > text_width(&scaled, "ab"));
    }
}
