// Rounded wave crests leave the words against a quiet sky-blue field.
use rune::{Icon, Pixels};

pub const DOVE: Icon = Icon {
    name: "allo-dove",
    view: 160.,
    body: r#"<path fill="currentColor" d="M6 83L21 77Q29 61 48 73L59 81C48 60 50 44 54 30Q65 52 80 58Q69 38 83 11C92 51 135 61 105 95L147 117L124 122L118 137L84 110C38 120 44 79 6 83Z"/>"#,
};

pub fn background() -> Pixels {
    let (w, h) = (1600, 900);
    let mut data = vec![255; w * h * 4];
    for x in 0..w {
        let t = x as f32 / w as f32;
        let swell = 137. * t.powi(4) - 35. * (1. - t).powi(3);
        let crest = 827. + 32. * (6.5 * t + 0.3).sin() - swell;
        let foam = 848. + 26. * (9. * t - 1.).sin() - swell;
        let tide = 885. + 17. * (10. * t + 2.3).sin() - swell * 0.84;
        for y in 0..h {
            let i = (y * w + x) * 4;
            let v = y as f32;
            let color = if v > tide {
                [125, 211, 252]
            } else if v > foam {
                [186, 230, 253]
            } else if v > crest {
                [214, 238, 255]
            } else {
                [240, 249, 255]
            };
            data[i..i + 3].copy_from_slice(&color);
        }
    }
    let pixels = Pixels::new();
    pixels.set(w as u32, h as u32, data);
    pixels
}
