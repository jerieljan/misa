// Mirrored printer's ornaments interrupt the double rule at each corner.
pub fn background() -> rune::Pixels {
    crate::theme::painted_background(|x, y, grain| {
        let u = x.min(1599. - x);
        let v = y.min(899. - y);
        let (dx, dy) = ((u - 62.).abs(), (v - 62.).abs());
        let edge = u.min(v);
        if (u.max(v) > 62. && ((36. ..39.).contains(&edge) || edge == 46.))
            || dx + dy == 26.
            || dx + dy == 27.
            || (dx.min(dy) <= 2. && dx.max(dy) < 16.)
            || (dx.max(dy) <= 5. && dx + dy >= 8.)
        {
            return [159, 29, 29];
        }
        if (dx - 9.).hypot(dy - 9.) < 3. || (dx + dy == 21.) {
            return [168, 122, 57];
        }
        let tint = grain * 4. - 5. * (1. - edge / 250.).max(0.);
        [239., 233., 220.].map(|c| (c + tint).round() as u8)
    })
}
