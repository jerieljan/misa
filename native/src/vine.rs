// Ordinary Time. A two-tone olive branch cut into an emerald field.
use rune::Pixels;

const WIDTH: usize = 1600;
const HEIGHT: usize = 900;
const STEM: [u8; 3] = [106, 103, 58];

fn stem(y: f32) -> f32 {
    87. + 28. * ((y - 40.) / 82.).sin() + 16. * ((y + 40.) / 175.).sin()
}

// Work in coordinates along and across each blade. Both halves share a curved
// midrib. Leave the vein and tapered engraving marks open to the ground.
fn sprig(data: &mut [u8], base: f32, tip: (f32, f32), width: f32, bend: f32, olive: bool) {
    let x0 = stem(base);
    let (dx, dy) = (tip.0 - x0, tip.1 - base);
    let len = dx.hypot(dy);
    let margin = width + bend.abs();
    let left = (x0.min(tip.0) - margin) as usize;
    let right = (x0.max(tip.0) + margin) as usize;
    let top = (tip.1 - margin) as usize;
    let bottom = HEIGHT.min((base + margin) as usize);
    for y in top..bottom {
        for x in left..right {
            let (u, v) = (x as f32 - x0, y as f32 - base);
            let t = (dx * u + dy * v) / (len * len);
            if !(0.0..1.0).contains(&t) {
                continue;
            }
            let arc = 4. * t * (1. - t);
            let d = (dx * v - dy * u) / len - bend * arc;
            let stalk = if olive { 0.26 } else { 0.05 };
            let color = if t < stalk {
                if d.abs() > 1.4 {
                    continue;
                }
                STEM
            } else if olive {
                let radius = width * 2. * ((t - stalk) * (1. - t)).sqrt() / (1. - stalk);
                if d.abs() > radius {
                    continue;
                }
                if (d - radius * 0.56).abs() < 1.6 && (0.54..0.92).contains(&t) {
                    STEM
                } else {
                    [79, 90, 49]
                }
            } else {
                let radius = arc * width;
                if d.abs() > radius || d.abs() < 1.6 * (1. - t) + 0.35 {
                    continue;
                }
                let side = d * bend.signum();
                let edge = d.abs() / radius;
                let hatch = (t * 11. - edge * 1.12).rem_euclid(1.);
                if side < 0. && hatch < 0.28 * (1. - edge) && t < 0.84 {
                    continue;
                }
                if side > 0. {
                    [19, 89, 69]
                } else {
                    [53, 108, 79]
                }
            };
            let index = (y * WIDTH + x) * 4;
            data[index..index + 3].copy_from_slice(&color);
        }
    }
}

pub fn background() -> Pixels {
    let mut data = vec![255; WIDTH * HEIGHT * 4];
    for y in 0..HEIGHT {
        let v = y as f32 / HEIGHT as f32;
        let spine = stem(y as f32);
        for x in 0..WIDTH {
            let u = x as f32 / WIDTH as f32;
            // Dither the dark gradient to avoid visible bands on projectors.
            let grain = ((x * 17 + y * 23) % 31) as f32 / 31.;
            let light = (1. - u) * (1. - v * 0.72);
            let color = if y > 99 && (x as f32 - spine).abs() < 1.6 + v * 3. {
                STEM
            } else {
                [
                    3,
                    (32. + 32. * light + grain) as u8,
                    (28. + 25. * light + grain) as u8,
                ]
            };
            let index = (y * WIDTH + x) * 4;
            data[index..index + 3].copy_from_slice(&color);
        }
    }

    // The stem runs out of the frame at the foot of the slide.
    for (base, tip, width, bend) in [
        (114., (72., 12.), 14., -9.),
        (164., (185., 51.), 17., 13.),
        (204., (25., 93.), 20., -16.),
        (252., (220., 149.), 20., -13.),
        (302., (14., 215.), 18., 11.),
        (342., (208., 268.), 19., -16.),
        (407., (10., 313.), 16., -9.),
        (458., (191., 364.), 24., 21.),
        (525., (-17., 432.), 18., -12.),
        (567., (176., 464.), 16., -12.),
        (627., (0., 544.), 19., 13.),
        (683., (214., 551.), 24., 16.),
        (718., (16., 641.), 15., -7.),
        (793., (219., 687.), 21., -15.),
        (835., (-7., 728.), 20., -14.),
        (906., (187., 790.), 23., 24.),
    ] {
        sprig(&mut data, base, tip, width, bend, false);
    }
    for (base, tip) in [
        (176., (183., 140.)),
        (256., (83., 217.)),
        (391., (117., 350.)),
        (471., (31., 431.)),
        (606., (129., 564.)),
        (774., (51., 730.)),
        (838., (112., 801.)),
    ] {
        sprig(&mut data, base, tip, 11., 1., true);
    }
    let pixels = Pixels::new();
    pixels.set(WIDTH as u32, HEIGHT as u32, data);
    pixels
}
