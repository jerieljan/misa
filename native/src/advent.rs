// A stable night sky shared by every preview, thumbnail and audience frame.
use rune::Pixels;

fn noise(mut n: u32) -> f32 {
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb352d);
    n ^= n >> 15;
    n = n.wrapping_mul(0x846ca68b);
    n ^= n >> 16;
    n as f32 / u32::MAX as f32
}
pub fn sky() -> Pixels {
    let (w, h) = (1920u32, 1080u32);
    let mut data = vec![255; (w * h * 4) as usize];
    for x in 0..w {
        let u = x as f32 / w as f32;
        let mut hills = [0.; 4];
        for (i, edge) in hills.iter_mut().enumerate() {
            let k = i as f32;
            *edge = 0.90 + k * 0.031 - 0.11 * (2. * u - 1.).powi(4)
                + 0.024 * (12. * u + 3. * k).sin()
                + 0.012 * (29. * u + k).sin()
                + 0.004 * (79. * u + 2. * k).cos();
        }
        for y in 0..h {
            let v = y as f32 / h as f32;
            let (dx, dy) = ((u - 0.5) * 16. / 9., v - 0.108);
            let r = dx.hypot(dy);
            let glow = 1. / (1. + (r * 22.).powi(2));
            let cross = (1. - dx.abs() * 850.).max(0.) * (1. - dy.abs() * 13.).max(0.)
                + (1. - dy.abs() * 850.).max(0.) * (1. - dx.abs() * 23.).max(0.);
            let star = (1. - (dx.abs() * dy.abs() * 38000. + r * 27.)).max(0.);
            let arc = [0.066, 0.072, 0.086]
                .iter()
                .map(|a| (1. - (r - a).abs() * 1200.).max(0.))
                .sum::<f32>();
            let rays = if (0.022..0.063).contains(&r) {
                (dy.atan2(dx) * 24.).cos().max(0.).powi(16) * (0.063 - r) * 9.
            } else {
                0.
            };
            let light = glow * 0.5 + cross + star + arc * 0.42 + rays;
            let haze = v.powi(5) * (0.65 + 0.35 * (u * 7.).cos());
            let mut rgb = [
                13. + 22. * v + 160. * haze,
                17. + 18. * v + 83. * haze,
                48. + 43. * v + 57. * haze,
            ];
            for (i, c) in rgb.iter_mut().enumerate() {
                *c += light * [255., 205., 115.][i]
            }
            let seed = (x / 60) + (y / 60) * 32;
            let d = (x % 60) as f32 - noise(seed + 17) * 58.;
            let e = (y % 60) as f32 - noise(seed + 219) * 58.;
            let speck = (1. - (d * d + e * e) * 0.4).max(0.) * noise(seed) * 180. * (1. - v);
            for c in &mut rgb {
                *c += speck
            }
            for (i, edge) in hills.iter().enumerate() {
                if v > *edge {
                    rgb = [
                        [73., 62., 107.],
                        [49., 43., 82.],
                        [30., 30., 62.],
                        [15., 18., 43.],
                    ][i];
                }
            }
            let grain = (noise(x + w * y) - 0.5) * 4.;
            let offset = ((x + w * y) * 4) as usize;
            for i in 0..3 {
                data[offset + i] = (rgb[i] + grain) as u8;
            }
        }
    }
    let pixels = Pixels::new();
    pixels.set(w, h, data);
    pixels
}
