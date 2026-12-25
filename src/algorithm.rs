//! libpHash's Radon image digest with sigma = gamma = 1. Sample 180 lines
//! through the center, then encode the DCT of their normalized variances.

use crate::Rgb;
use std::{
    array,
    f64::consts::{PI, SQRT_2},
    sync::OnceLock,
};

const ANGLES: usize = 180;
const COEFFS: usize = 40;

// CImg uses an order-zero Deriche filter with replicated borders. The
// recurrence is single precision and the result is truncated after each axis.
fn blur_line(pixels: &mut [u8], stride: usize, forward: &mut [f32]) {
    let alpha = 1.695_f32;
    let e = (-alpha).exp();
    let b1 = -2.0 * e;
    let b2 = (-2.0 * alpha).exp();
    let a0 = (1.0 - e) * (1.0 - e) / (1.0 + 2.0 * alpha * e - b2);
    let a1 = a0 * (alpha - 1.0) * e;
    let a2 = a0 * (alpha + 1.0) * e;
    let a3 = -a0 * b2;

    let mut prev = pixels[0] as f32;
    let mut y1 = (a0 + a1) / (1.0 + b1 + b2) * prev;
    let mut y2 = y1;
    for (i, out) in forward.iter_mut().enumerate() {
        let value = pixels[i * stride] as f32;
        *out = a0 * value + a1 * prev - b1 * y1 - b2 * y2;
        prev = value;
        y2 = y1;
        y1 = *out;
    }

    let mut next = prev;
    let mut after = next;
    y1 = (a2 + a3) / (1.0 + b1 + b2) * next;
    y2 = y1;
    for i in (0..forward.len()).rev() {
        let value = a2 * next + a3 * after - b1 * y1 - b2 * y2;
        after = next;
        next = pixels[i * stride] as f32;
        y2 = y1;
        y1 = value;
        pixels[i * stride] = (forward[i] + value) as u8;
    }
}

fn luminance(image: &Rgb<'_>) -> Vec<u8> {
    let (w, h) = (image.width, image.height);
    let mut gray: Vec<u8> = image
        .pixels
        .chunks_exact(3)
        .map(|rgb| {
            let y = 66 * u32::from(rgb[0]) + 129 * u32::from(rgb[1]) + 25 * u32::from(rgb[2]);
            16 + ((y + 128) >> 8) as u8
        })
        .collect();
    let mut scratch = vec![0.0; w.max(h)];
    if w > 1 {
        for row in gray.chunks_exact_mut(w) {
            blur_line(row, 1, &mut scratch[..w]);
        }
    }
    if h > 1 {
        for x in 0..w {
            blur_line(&mut gray[x..], w, &mut scratch[..h]);
        }
    }
    gray
}

fn line_variance(gray: &[u8], w: usize, h: usize, angle: usize) -> f64 {
    let (dy, dx) = (PI * angle as f64 / ANGLES as f64).sin_cos();
    let (right, bottom) = ((w - 1) as f64, (h - 1) as f64);
    let length = w.max(h);
    let (mut sum, mut squares, mut count) = (0.0, 0.0, 0.0);
    for i in 0..length {
        let t = i as f64 - (length / 2) as f64;
        let x = right * 0.5 + t * dx;
        let y = bottom * 0.5 + t * dy;
        if x < 0.0 || x > right || y < 0.0 || y > bottom {
            continue;
        }
        let (x0, y0) = (x as usize, y as usize);
        let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
        let (fx, fy) = (x - x0 as f64, y - y0 as f64);
        // Round the bilinear sample to a byte before accumulating moments.
        let sample = (1.0 - fx) * (1.0 - fy) * gray[y0 * w + x0] as f64
            + fx * (1.0 - fy) * gray[y0 * w + x1] as f64
            + (1.0 - fx) * fy * gray[y1 * w + x0] as f64
            + fx * fy * gray[y1 * w + x1] as f64;
        let value = (sample + 0.5) as u8 as f64;
        sum += value;
        squares += value * value;
        count += 1.0;
    }
    if count == 0.0 {
        0.0
    } else {
        squares / count - sum * sum / (count * count)
    }
}

fn digest(lines: &[f64; ANGLES]) -> Vec<u8> {
    let n = ANGLES as f64;
    let sum = lines.iter().sum::<f64>();
    let squares = lines.iter().map(|v| v * v).sum::<f64>();
    let variance = squares / n - sum * sum / (n * n);
    if variance <= 0.0 {
        return vec![0; COEFFS];
    }
    let normalized = lines.map(|v| (v - sum / n) / variance.sqrt());
    static BASIS: OnceLock<Vec<[f64; ANGLES]>> = OnceLock::new();
    let basis = BASIS.get_or_init(|| {
        (0..COEFFS)
            .map(|k| array::from_fn(|i| (PI * (2 * i + 1) as f64 * k as f64 / (2.0 * n)).cos()))
            .collect()
    });
    let mut low = 0.0_f64;
    let mut high = 0.0_f64;
    let mut coeffs = [0.0; COEFFS];
    for (k, row) in basis.iter().enumerate() {
        let dot = row.iter().zip(&normalized).map(|(a, b)| a * b).sum::<f64>();
        coeffs[k] = if k == 0 {
            dot / n.sqrt()
        } else {
            dot * SQRT_2 / n.sqrt()
        };
        low = low.min(coeffs[k]);
        high = high.max(coeffs[k]);
    }
    if high == low {
        return vec![0; COEFFS];
    }
    coeffs
        .iter()
        .map(|v| (255.0 * (v - low) / (high - low)) as u8)
        .collect()
}

/// Return the 40 coefficient bytes used by the Radon correlation metric.
pub fn hash(image: &Rgb<'_>) -> Vec<u8> {
    let gray = luminance(image);
    digest(&array::from_fn(|k| {
        line_variance(&gray, image.width, image.height, k)
    }))
}

#[test]
fn matches_libphash_on_rgb_pngs() {
    // Reference vectors from engine.native_image("radon", path).
    for (width, height, expected) in [
        (1, 1, [0; COEFFS]),
        (
            31,
            17,
            [
                115, 155, 255, 0, 164, 223, 37, 80, 208, 117, 110, 118, 128, 122, 97, 114, 121,
                118, 78, 121, 122, 110, 125, 109, 113, 114, 114, 118, 123, 114, 116, 118, 114, 118,
                120, 116, 124, 113, 110, 118,
            ],
        ),
        (
            18,
            42,
            [
                93, 95, 142, 125, 0, 75, 142, 66, 255, 101, 106, 105, 119, 151, 84, 50, 144, 102,
                85, 96, 25, 73, 154, 105, 96, 37, 32, 137, 161, 88, 31, 64, 132, 146, 100, 54, 50,
                120, 138, 88,
            ],
        ),
    ] {
        let pixels = (0..width * height * 3)
            .map(|i| (i * 71 + i / 29 * 11) as u8)
            .collect::<Vec<_>>();
        assert_eq!(
            hash(&Rgb {
                width,
                height,
                pixels: &pixels
            }),
            expected
        );
    }
}
