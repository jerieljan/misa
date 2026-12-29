// Eucharistic Adoration. The gilded host sits above the reading area, in the opening
// between two shallow vaults. All distances are in the 1600 × 900 slide space.
use rune::Pixels;
use std::f32::consts::TAU;

fn cover(distance: f32) -> f32 {
    (0.5 - distance).clamp(0., 1.)
}

fn monstrance(x: f32, y: f32) -> f32 {
    let r = (x * x + y * y).sqrt();
    if r < 34. {
        // The raised cross and two concentric rims of the host.
        let cross = (x - 3.3)
            .max(y.abs() - 21.)
            .min((x - 14.).max((y + 6.).abs() - 3.3));
        return cover(cross)
            .max(cover((r - 26.).abs() - 0.75))
            .max(cover((r - 31.).abs() - 2.));
    }

    // Fold the circle into 24 sectors. Each has one faceted lance and
    // a shorter needle with a pearl between it and its neighbor.
    let sector = y.atan2(x) * (24. / TAU);
    let distance = (sector - sector.round()).abs();
    let side = distance * r * (TAU / 24.);
    let tip = if sector.round() % 3. == 0. { 80. } else { 68. };
    let lance = cover((side - (tip - r) * 0.105).max(35. - r));
    let gap = (0.5 - distance) * r * (TAU / 24.);
    let needle = cover((gap - 0.95).max((r - 44.).abs() - 8.));
    let pearl = cover((gap * gap + (r - 57.).powi(2)).sqrt() - 1.9);
    (lance * if sector < sector.round() { 1. } else { 0.55 })
        .max(needle)
        .max(pearl)
}

pub fn background() -> Pixels {
    let (w, h) = (1600u32, 900u32);
    let mut data = vec![255; (w * h * 4) as usize];
    for i in 0..w / 2 {
        let x = 799.5 - i as f32;
        let u = x / 800.;
        let arch = 89. + 135. * (1. - (1. - u * u).sqrt());
        let opening = ((x - 75.) / 300.).clamp(0., 1.);
        let tiles = ((x - 10.) % 24. - 12.).abs();
        for j in 0..h {
            let y = j as f32 + 0.5;
            let mut wash = 0.08 + 0.13 * u * u + 0.13 * (y / 900.).powi(2);
            let mut gilding = 0.;
            if y < 226. {
                let d = y - arch;
                wash += opening * (0.21 * cover(d) + 0.48 * cover(d + 17.));
                if x < 82. {
                    gilding = monstrance(x, y - 90.);
                } else {
                    gilding = cover(105. - x)
                        * (0.78 * cover(d.abs() - 1.4)
                            + 0.60 * cover((d + 16.).abs() - 0.7)
                            + 0.55 * cover(tiles + (d + 8.).abs() - 3.5));
                    gilding = gilding.max(cover((x - 101.).abs() * 0.6 + d.abs() - 6.));
                }
            }
            let offset = ((j * w + i) * 4) as usize;
            for (c, channel) in data[offset..offset + 3].iter_mut().enumerate() {
                let white = 255. - [0., 11., 38.][c] * wash;
                *channel = (white + ([202., 151., 49.][c] - white) * gilding) as u8;
            }
            let mirror = ((j * w + w - 1 - i) * 4) as usize;
            data.copy_within(offset..offset + 4, mirror);
        }
    }
    let pixels = Pixels::new();
    pixels.set(w, h, data);
    pixels
}
