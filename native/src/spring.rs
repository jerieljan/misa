// Quiet baptismal water bands along the lower edge on a warm light ground.
pub fn background() -> rune::Pixels {
    crate::theme::painted_background(|x, y, grain| {
        let t = x / 1600.;
        let swell = 48. * t.powi(3) - 14. * (1. - t).powi(2);
        let water = 846. + 10. * (9. * t + 0.4).sin() - swell;
        let depth = y - water;
        let color = if (depth + 9.).abs() < 1.1 {
            [177., 144., 82.]
        } else if depth > 26. + 7. * (16. * t).cos() {
            [45., 92., 103.]
        } else if depth > 11. + 4. * (14. * t).sin() {
            [88., 137., 146.]
        } else if depth > 0. {
            [147., 185., 187.]
        } else {
            let wash = 17. * (y / 900.).powi(2);
            [
                244. - wash + grain * 2.,
                245. - wash * 0.4 + grain * 2.,
                239. + wash * 0.2 + grain * 2.,
            ]
        };
        color.map(|v| v.clamp(0., 255.) as u8)
    })
}
