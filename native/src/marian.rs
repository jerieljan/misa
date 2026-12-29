// The crown of twelve stars (Revelation 12:1) encircles a crescent.
pub fn background() -> rune::Pixels {
    use std::f32::consts::TAU;
    let stars: [(f32, f32); 12] = std::array::from_fn(|i| {
        let a = i as f32 * TAU / 12.;
        (92. * a.sin(), 92. * a.cos())
    });
    crate::theme::painted_background(|x, y, grain| {
        let (u, v) = (x - 122., y - 450.);
        let glow = (1. - u.hypot(v) / 1500.).max(0.);
        if u.abs() < 116. {
            let radius = u.hypot(v);
            let gold = [235., 196., 110.].map(|c| (c + grain * 9. - v / 15.) as u8);
            if (radius - 115.).abs() < 1.
                || (radius - 69.).abs() < 0.8
                || (u.abs() < 1. && v.abs() > 115.)
                || (u.abs() + (v.abs() - 147.).abs() < 7.)
                || (u.hypot(v + 4.) < 54. && u.hypot(v + 22.) > 58.)
            {
                return gold;
            }
            if (74. ..110.).contains(&radius) {
                for (cx, cy) in stars {
                    let (dx, dy) = ((u - cx).abs(), (v - cy).abs());
                    if dx + 0.34 * dy < 5.
                        || dy + 0.38 * dx < 5.
                        || (dx - dy).abs() + 0.36 * (dx + dy) < 5.
                    {
                        return gold;
                    }
                }
            }
        }
        let shade = grain * 2. + 3. * (1. - y / 900.);
        [
            (6. + 8. * glow + shade) as u8,
            (21. + 30. * glow + shade) as u8,
            (59. + 57. * glow + shade) as u8,
        ]
    })
}
