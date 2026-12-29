// Baptismal water and a descending dove in the right margin.
use rune::{Icon, Pixels};

pub const DOVE: Icon = Icon {
    name: "allo-dove",
    view: 160.,
    body: r#"<path fill="currentColor" d="M80 143L74 132Q67 126 69 115L64 101Q26 94 12 56Q26 68 40 70Q15 55 6 20Q31 46 51 51Q68 56 71 80L75 54L63 29Q80 34 97 29L85 54L89 80Q92 56 109 51Q129 46 154 20Q145 55 120 70Q134 68 148 56Q134 94 96 101L91 115Q93 126 86 132Z"/>"#,
};

pub fn background() -> Pixels {
    let mut data = vec![255; 1600 * 900 * 4];
    for x in 0..1600 {
        let t = x as f32 / 1600.;
        let swell = 156. * t.powi(16);
        let water = 868. + 8. * (12. * t).sin() - swell;
        for y in 0..900 {
            let depth = y as f32 - water;
            let ring = (x as f32 - 1440.).hypot(y as f32 - 609.);
            let color = if (ring - 98.).abs() < 1.5 || (depth + 9.).abs() < 1. {
                [177., 144., 82.]
            } else if depth > 24. + 8. * (19. * t).cos() {
                [45., 92., 103.]
            } else if depth > 10. + 4. * (16. * t).sin() {
                [88., 137., 146.]
            } else if depth > 0. {
                [147., 185., 187.]
            } else {
                let wash = 17. * (y as f32 / 900.).powi(2);
                [244. - wash, 245. - wash * 0.4, 239. + wash * 0.2]
            };
            let i = (y * 1600 + x) * 4;
            data[i..i + 3].copy_from_slice(&color.map(|v| v as u8));
        }
    }
    let pixels = Pixels::new();
    pixels.set(1600, 900, data);
    pixels
}
