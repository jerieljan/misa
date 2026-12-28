// A hanging five-point parol with folded paper tails and a capiz shell border.
use rune::Pixels;
use std::f32::consts::TAU;

fn lantern(x: f32, y: f32) -> Option<[u8; 3]> {
    const LIGHT: [u8; 3] = [255, 238, 165];
    const BRASS: [u8; 3] = [213, 131, 50];
    let r = x.hypot(y);
    if y < -116. && x.abs() < 1.4 {
        return Some(BRASS);
    }
    if r <= 123. {
        // Fold the plane onto one point. The spine and the two diagonals
        // divide each point into four translucent panes.
        let sector = x.atan2(-y) * (5. / TAU);
        let a = (sector - sector.round()) * (TAU / 5.);
        let u = r * a.cos();
        let v = r * a.sin().abs();
        let edge = u + 2.75 * v;
        let vein = u - 1.42 * v;
        let pane = if r < 11. || (r - 118.).abs() < 2. || (r - 98.).abs() < 1.6 {
            LIGHT
        } else if edge <= 119. {
            if edge > 113. || v < 1.4 || (vein - 36.).abs() < 2. {
                LIGHT
            } else if vein < 36. {
                if a < 0. {
                    [244, 120, 44]
                } else {
                    [255, 169, 54]
                }
            } else if a < 0. {
                [255, 202, 74]
            } else {
                [237, 86, 39]
            }
        } else if r < 97. {
            if edge < 126. {
                BRASS
            } else if u - v * 1.376 < 3. {
                LIGHT
            } else if u - v * 1.376 < 19. {
                [174, 42, 56]
            } else {
                [100, 32, 61]
            }
        } else if r < 117. {
            let tile = (sector * 10.).fract().abs();
            if !(0.08..0.92).contains(&tile) {
                BRASS
            } else if (tile - 0.5).abs() * 20. + (r - 108.).abs() < 7. {
                LIGHT
            } else {
                [228, 128, 52]
            }
        } else {
            return None;
        };
        return Some(pane);
    }
    if (97.0..355.).contains(&y) {
        let t = (y - 97.) / 258.;
        let center = 72. + 30. * (t * 4.8).sin() + 18. * t;
        let fold = x.abs() - center;
        if t < 0.085 && fold.abs() < 9. {
            return Some(LIGHT);
        }
        let width = 5. + 16. * (t * std::f32::consts::PI).sin();
        if fold.abs() < width && t < 0.93 + fold.abs() * 0.008 {
            return Some(if fold < -width * 0.62 {
                LIGHT
            } else if fold < -1. {
                [245, 165, 58]
            } else if fold < width * 0.68 {
                [198, 53, 46]
            } else {
                BRASS
            });
        }
    }
    None
}

pub fn background() -> Pixels {
    let (w, h) = (1600, 900);
    let mut data = vec![255; w * h * 4];
    let mut seed = 1987u32;
    for (i, pixel) in data.chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % w) as f32, (i / w) as f32);
        let (dx, dy) = (x - 1440., y - 269.);
        if dx.abs() < 140.
            && dy < 355.
            && let Some(color) = lantern(dx, dy)
        {
            pixel[..3].copy_from_slice(&color);
            continue;
        }
        let glow = 1. / (1. + (dx * dx + dy * dy) / 16500.);
        let dusk = (y / h as f32).powi(3);
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let dither = (seed >> 29) as f32 * 0.6 - 2.;
        pixel[0] = (11. + 22. * dusk + 168. * glow + dither) as u8;
        pixel[1] = (23. + 3. * dusk + 75. * glow + dither) as u8;
        pixel[2] = (54. + 10. * dusk + 6. * glow + dither) as u8;
    }
    // Sparkles follow the scalloped strings of lights above the words.
    for (cx, cy, radius) in [
        (235., 41., 7.),
        (698., 64., 4.),
        (1103., 42., 6.),
        (1350., 83., 5.),
        (1462., 503., 8.),
        (1362., 656., 6.),
        (1455., 732., 11.),
        (1538., 699., 4.),
        (1321., 367., 5.),
    ] {
        sparkle(&mut data, cx, cy, radius);
    }
    for i in 0..36 {
        let x = 16. + i as f32 * 37.;
        let y = 48. - 23. * ((x - 650.) / 147.).cos();
        sparkle(&mut data, x, y, if i % 4 == 0 { 5. } else { 2.7 });
    }
    let pixels = Pixels::new();
    pixels.set(w as u32, h as u32, data);
    pixels
}

fn sparkle(data: &mut [u8], cx: f32, cy: f32, radius: f32) {
    for y in (cy - 24.) as usize..(cy + 24.) as usize {
        for x in (cx - 24.) as usize..(cx + 24.) as usize {
            let u = (x as f32 - cx).abs() / radius;
            let v = (y as f32 - cy).abs() / radius;
            let fade = (1. - (u * u + v * v) * (radius / 24.).powi(2)).max(0.);
            let light = (1. - u * v * 6. - (u + v) * 0.56).max(0.)
                + 0.65 * fade * fade / (1. + 4. * (u * u + v * v));
            let i = (y * 1600 + x) * 4;
            for (c, gold) in [255., 195., 99.].into_iter().enumerate() {
                data[i + c] = (data[i + c] as f32 + gold * light) as u8;
            }
        }
    }
}
