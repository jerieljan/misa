// A draped gold rosary hanging along the left margin on Marian blue.
pub fn background() -> rune::Pixels {
    // Symmetric loop descending from the top edge to the centerpiece at (122, 558).
    let loop_x = |t: f32| 64. * (1. - t).powf(0.72);
    let loop_y = |t: f32| 558. * t;

    // Precompute bead positions (x, y, radius): loop decades + authentic 1-3-1 tail.
    let mut beads: Vec<(f32, f32, f32)> = Vec::with_capacity(40);
    for side in [-1.0_f32, 1.0_f32] {
        for i in 0..15 {
            let t = 0.04 + i as f32 * 0.061;
            let r = if i % 6 == 5 { 7.2 } else { 5.0 };
            beads.push((122. + side * loop_x(t), loop_y(t), r));
        }
    }
    // Tail beads below the centerpiece: 1 Our Father, 3 Hail Marys, 1 Our Father.
    for &(y, r) in &[
        (600., 6.8),
        (629., 5.0),
        (649., 5.0),
        (669., 5.0),
        (698., 6.8),
    ] {
        beads.push((122., y, r));
    }

    crate::theme::painted_background(|x, y, grain| {
        let (u, v) = (x - 122., y - 470.);
        let glow = (1. - u.hypot(v) / 1450.).max(0.);

        if x < 215. {
            // 1. Beads with subtle spherical shading.
            for &(bx, by, r) in &beads {
                let d = (x - bx).hypot(y - by);
                if d <= r {
                    let shade = 1. - 0.36 * (d / r).powi(2)
                        + 0.16 * ((bx - x) * 0.6 + (by - y) * 0.8) / r;
                    return [232., 194., 112.]
                        .map(|c| (c * shade + grain * 6.).clamp(0., 255.) as u8);
                }
            }

            // 2. Centerpiece oval medal at (122, 558).
            let md = ((x - 122.) / 11.).hypot((y - 558.) / 15.);
            if md <= 1. {
                let rim = if md > 0.72 { 1.04 } else { 0.86 };
                return [232., 194., 112.].map(|c| (c * rim + grain * 6.).clamp(0., 255.) as u8);
            }

            // 3. Slender gold cross below the tail (y = 728..838, crossbar at y = 762).
            let cx = (x - 122.).abs();
            let shaft = cx < 3.6 && (728. ..=838.).contains(&y);
            let bar = cx < 34. && (y - 762.).abs() < 3.6;
            let flare_v = cx < 5.6 && ((728. ..=734.).contains(&y) || (832. ..=838.).contains(&y));
            let flare_h = (28. ..=34.).contains(&cx) && (y - 762.).abs() < 5.6;
            if shaft || bar || flare_v || flare_h {
                let bevel = 1. - 0.18 * (cx / 34.).min(1.);
                return [235., 198., 116.].map(|c| (c * bevel + grain * 6.).clamp(0., 255.) as u8);
            }

            // 4. Delicate gold chain connecting loop, centerpiece, tail, and cross.
            let on_loop = y <= 558. && ((x - 122.).abs() - loop_x(y / 558.)).abs() < 1.1;
            let on_tail = (558. ..=732.).contains(&y) && cx < 1.1;
            if on_loop || on_tail {
                return [206., 170., 98.].map(|c| (c + grain * 6.).clamp(0., 255.) as u8);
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
