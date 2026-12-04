//! Picks 2 to 5 light colors from an album cover.

use image::{ImageReader, Limits};
use std::io::Cursor;

pub type Rgb = [u8; 3];
type Lab = [f32; 3];

const GROUPS: usize = 8;
const MAX_COLORS: usize = 5;
/// Colors closer than this look the same on the edge of a screen.
const MIN_DISTANCE: f32 = 16.0;

/// `None` when the bytes are not a readable image.
pub fn extract(bytes: &[u8]) -> Option<Vec<Rgb>> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(8_192);
    limits.max_image_height = Some(8_192);
    reader.limits(limits);
    let small = reader.decode().ok()?.thumbnail(64, 64).into_rgb8();
    let pixels: Vec<Lab> = small.pixels().map(|p| to_lab(p.0)).collect();
    Some(choose(&pixels))
}

fn choose(pixels: &[Lab]) -> Vec<Rgb> {
    let mut groups = k_means(pixels);
    // A colorful small area makes a better light than a large gray one.
    let weight = |(color, count): &(Lab, usize)| (*count as f32).sqrt() * (4.0 + chroma(*color));
    groups.sort_by(|a, b| weight(b).total_cmp(&weight(a)));
    let mut chosen: Vec<Lab> = Vec::new();
    for (color, _) in groups {
        let color = lit(color);
        if chosen.len() < MAX_COLORS
            && chosen
                .iter()
                .all(|c| distance(*c, color) > MIN_DISTANCE * MIN_DISTANCE)
        {
            chosen.push(color);
        }
    }
    if let [only] = chosen[..] {
        chosen.push([(only[0] + 22.0).min(95.0), only[1] * 0.8, only[2] * 0.8]);
    }
    chosen.into_iter().map(to_rgb).collect()
}

/// Black cannot glow, so lift dark colors.
fn lit(color: Lab) -> Lab {
    [color[0].clamp(38.0, 88.0), color[1], color[2]]
}

fn k_means(pixels: &[Lab]) -> Vec<(Lab, usize)> {
    let Some(first) = pixels.first() else {
        return Vec::new();
    };
    // Start from pixels far from each other, so results never depend on chance.
    let mut centers = vec![*first];
    while centers.len() < GROUPS {
        let gap = |p: &Lab| {
            centers
                .iter()
                .map(|c| distance(*c, *p))
                .fold(f32::MAX, f32::min)
        };
        match pixels.iter().max_by(|a, b| gap(a).total_cmp(&gap(b))) {
            Some(far) if gap(far) > 1.0 => centers.push(*far),
            _ => break,
        }
    }
    let mut counts = vec![0; centers.len()];
    for _ in 0..8 {
        let mut sums = vec![[0.0; 3]; centers.len()];
        counts.fill(0);
        for pixel in pixels {
            let nearest = (0..centers.len())
                .min_by(|a, b| {
                    distance(centers[*a], *pixel).total_cmp(&distance(centers[*b], *pixel))
                })
                .unwrap_or(0);
            counts[nearest] += 1;
            for axis in 0..3 {
                sums[nearest][axis] += pixel[axis];
            }
        }
        for (center, (sum, count)) in centers.iter_mut().zip(sums.iter().zip(&counts)) {
            if *count > 0 {
                *center = sum.map(|s| s / *count as f32);
            }
        }
    }
    centers
        .into_iter()
        .zip(counts)
        .filter(|(_, count)| *count > 0)
        .collect()
}

fn distance(a: Lab, b: Lab) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum()
}

fn chroma(color: Lab) -> f32 {
    color[1].hypot(color[2])
}

// CIELAB with the D65 white point.
const WHITE: Lab = [0.950_47, 1.0, 1.088_83];

fn to_lab(rgb: Rgb) -> Lab {
    let [r, g, b] = rgb.map(|v| {
        let v = f32::from(v) / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    let f = |v: f32| {
        if v > 0.008_856 {
            v.cbrt()
        } else {
            7.787 * v + 16.0 / 116.0
        }
    };
    let x = f((0.412_456 * r + 0.357_576 * g + 0.180_438 * b) / WHITE[0]);
    let y = f(0.212_673 * r + 0.715_152 * g + 0.072_175 * b);
    let z = f((0.019_334 * r + 0.119_192 * g + 0.950_304 * b) / WHITE[2]);
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

fn to_rgb(lab: Lab) -> Rgb {
    let y = (lab[0] + 16.0) / 116.0;
    let f = |v: f32| {
        if v.powi(3) > 0.008_856 {
            v.powi(3)
        } else {
            (v - 16.0 / 116.0) / 7.787
        }
    };
    let (x, y, z) = (
        f(y + lab[1] / 500.0) * WHITE[0],
        f(y),
        f(y - lab[2] / 200.0) * WHITE[2],
    );
    [
        3.240_454 * x - 1.537_139 * y - 0.498_531 * z,
        -0.969_266 * x + 1.876_011 * y + 0.041_556 * z,
        0.055_643 * x - 0.204_026 * y + 1.057_225 * z,
    ]
    .map(|v| {
        let v = if v <= 0.003_130_8 {
            v * 12.92
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        };
        (v.clamp(0.0, 1.0) * 255.0).round() as u8
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, ImageFormat, RgbImage};

    fn png(color_at: impl Fn(u32) -> Rgb) -> Vec<u8> {
        let image = RgbImage::from_fn(100, 100, |x, _| image::Rgb(color_at(x)));
        let mut out = Cursor::new(Vec::new());
        DynamicImage::from(image)
            .write_to(&mut out, ImageFormat::Png)
            .unwrap();
        out.into_inner()
    }

    #[test]
    fn lab_round_trips() {
        for rgb in [[0, 0, 0], [255, 255, 255], [200, 30, 90], [10, 200, 250]] {
            let back = to_rgb(to_lab(rgb));
            for i in 0..3 {
                assert!(rgb[i].abs_diff(back[i]) <= 1, "{rgb:?} {back:?}");
            }
        }
    }

    #[test]
    fn finds_both_main_colors() {
        let colors = extract(&png(|x| if x < 70 { [200, 30, 30] } else { [40, 90, 220] })).unwrap();
        assert!(colors.iter().any(|c| c[0] > 150 && c[2] < 100));
        assert!(colors.iter().any(|c| c[2] > 150 && c[0] < 100));
    }

    #[test]
    fn small_accent_beats_gray() {
        let colors = extract(&png(|x| if x < 85 { [90, 90, 90] } else { [250, 120, 0] })).unwrap();
        assert!(colors[0][0] > 200 && colors[0][2] < 80, "{colors:?}");
    }

    #[test]
    fn plain_and_black_covers_still_glow() {
        for color in [[0, 0, 0], [255, 255, 255], [120, 40, 160]] {
            let colors = extract(&png(|_| color)).unwrap();
            assert!((2..=MAX_COLORS).contains(&colors.len()));
            assert!(colors.iter().all(|c| c.iter().any(|v| *v > 60)));
        }
    }

    #[test]
    fn broken_image_is_refused() {
        assert!(extract(b"not an image").is_none());
        assert!(extract(&[]).is_none());
    }
}
