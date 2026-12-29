// A Paschal candle with a red cross and five grains of incense.
use rune::Pixels;

fn candle(x: f32, y: f32) -> [f32; 3] {
    let r = x.abs();
    let glow = 1. / (1. + (x * x + (y - 210.).powi(2)) / 19000.);
    let night = [14. + 118. * glow, 16. + 62. * glow, 26. + 10. * glow];
    if r > 85. {
        return night;
    }

    if (105.0..256.).contains(&y) {
        let t = (y - 105.) / 151.;
        let axis = 17. * (1. - t).powi(2) - 7. * (t * 5.).sin();
        let width = 39. * t * (1. - t.powi(4)).sqrt();
        let u = (x - axis).abs() / width;
        if u < 1. {
            let heat = (1. - u * u) * t;
            return [255., 148. + 145. * heat, 36. + 320. * heat];
        }
    }
    if r < 2.5 && y > 235. && y < 280. {
        return [65., 34., 18.];
    }
    if r <= 53. && y >= 266. + 7. * (1. - (x / 53.).powi(2)) {
        let light = (1. - 0.35 * (r / 53.).powi(3)) * (1. - (y - 270.) / 1050.);
        let cross =
            (r < 6. && (376.0..536.).contains(&y)) || (r < 40. && (420.0..432.).contains(&y));
        let grain = x
            .hypot(y - 426.)
            .min((r - 33.).hypot(y - 426.))
            .min(x.hypot(y - 383.))
            .min(x.hypot(y - 529.));
        let color = if grain < 5. {
            [255., 205., 97.]
        } else if cross {
            [162., 32., 24.]
        } else if matches!((y-456.).abs() as i32, 128..=131 | 139..=149) {
            [195., 126., 36.]
        } else {
            [255., 231., 183.]
        };
        return color.map(|v| v * light);
    }
    night
}

pub fn background() -> Pixels {
    let mut data = vec![255; 1600 * 900 * 4];
    let mut seed = 31u32;
    for (i, pixel) in data.chunks_exact_mut(4).enumerate() {
        let color = candle((i % 1600) as f32 - 1440., (i / 1600) as f32);
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let grain = (seed >> 29) as f32 * 0.5 - 1.75;
        for (channel, value) in pixel.iter_mut().zip(color) {
            *channel = (value + grain) as u8;
        }
    }
    let pixels = Pixels::new();
    pixels.set(1600, 900, data);
    pixels
}
