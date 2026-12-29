// Paired lancets with a bare cross cut into each shadowed recess.
pub fn background() -> rune::Pixels {
    crate::theme::painted_background(|x, y, grain| {
        let margin = x.min(1599. - x);
        let mut light = 15. * (1. - (y / 900.)) + grain * 6.;
        if margin < 250. {
            let u = (margin - 124.).abs();
            let v = (y - 450.).abs();
            let arch = (u + 96.).hypot((v - 250.).max(0.)) - 190.;
            let hatch = (u * 0.7 + y).rem_euclid(7.);
            light += if (u < 6. && (321. ..560.).contains(&y))
                || (u < 52. && (386. ..398.).contains(&y))
            {
                37.
            } else if arch.abs() < 2. || (arch - 13.).abs() < 1.5 {
                32.
            } else if (0. ..13.).contains(&arch) && hatch < 2. {
                17.
            } else if arch < 0. {
                -9. + grain * 5.
            } else {
                0.
            };
        }
        [46., 25., 63.].map(|c| (c + light) as u8)
    })
}
