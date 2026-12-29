// A rose and violet glass border fades away before the pinned song title.
pub fn background() -> rune::Pixels {
    crate::theme::painted_background(|x, y, grain| {
        let rose = (1. - y / 840.).max(0.) * (1. - (x - 800.).abs() / 4600.);
        let mut light = grain * 2.;
        if (540. ..790.).contains(&y) {
            let u = ((x - 800. + 100.).rem_euclid(200.) - 100.).abs();
            let v = (y - 665.).abs();
            let diamond = u + v * 0.8;
            let petal = (u - 25.).hypot(v * 0.8 - 25.);
            let pane = if (diamond - 100.).abs() < 2. || (petal - 35.).abs() < 1.6 {
                -13.
            } else if diamond < 12. || (diamond - 85.).abs() < 1.5 {
                58.
            } else if petal < 35. {
                if u > v * 0.8 { 22. } else { 12. }
            } else if diamond > 100. {
                -5.
            } else {
                5.
            };
            light += pane * (1. - v / 125.);
        }
        [
            (49. + 90. * rose + light) as u8,
            (25. + 34. * rose + light) as u8,
            (66. + 24. * rose + light) as u8,
        ]
    })
}
