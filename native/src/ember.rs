// Pentecost. Cut panes frame a cross in the open center of the flame.
use rune::Pixels;

const W: usize = 1600;
const H: usize = 900;

pub fn background() -> Pixels {
    let mut data = vec![255; W * H * 4];

    // Fill each pane one horizontal strip at a time. Only convex cuts are needed.
    let mut pane = |color: u32, vertices: &[(i32, i32)]| {
        let [_, r, g, b] = color.to_be_bytes();
        let mut a = *vertices.last().unwrap();
        for y in 0..H as i32 {
            let (mut left, mut right) = (W as i32, 0);
            for &b in vertices {
                if (a.1 > y) != (b.1 > y) {
                    let x = a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1);
                    left = left.min(x);
                    right = right.max(x);
                }
                a = b;
            }
            for x in left..right {
                let i = (y as usize * W + x as usize) * 4;
                data[i..i + 3].copy_from_slice(&[r, g, b]);
            }
        }
    };

    // The dark perimeter glass extends the same cuts to the edges of the slide.
    pane(0x460816, &[(0, 0), (1600, 0), (1600, 900), (0, 900)]);
    pane(0x570919, &[(1070, 0), (1445, 0), (1336, 343)]);
    pane(0x680e1e, &[(1452, 0), (1553, 0), (1343, 348)]);
    pane(0x510a1b, &[(1561, 0), (1600, 0), (1600, 240), (1508, 310)]);
    pane(0x650717, &[(1179, 900), (1308, 658), (1416, 782)]);
    pane(0x820f22, &[(1290, 900), (1423, 786), (1383, 900)]);
    pane(0x720b17, &[(1510, 769), (1600, 655), (1600, 900)]);
    pane(
        0x5a0a20,
        &[(1473, 816), (1504, 780), (1591, 900), (1481, 900)],
    );

    // The three tongues of fire share a single dark lead line at their roots.
    pane(
        0x9f0919,
        &[(1382, 329), (1517, 106), (1487, 280), (1426, 391)],
    );
    pane(
        0xc21f17,
        &[(1382, 339), (1421, 399), (1397, 468), (1364, 423)],
    );
    pane(0xb21516, &[(1493, 284), (1517, 396), (1430, 395)]);
    pane(
        0xbf3911,
        &[(1429, 403), (1514, 404), (1459, 441), (1404, 477)],
    );
    pane(0xa40d24, &[(1310, 322), (1398, 485), (1348, 531)]);
    pane(0xc21c1b, &[(1312, 398), (1341, 537), (1319, 591)]);
    pane(0x940d21, &[(1320, 610), (1346, 546), (1389, 689)]);
    pane(
        0xb5251a,
        &[(1325, 628), (1397, 706), (1442, 789), (1369, 712)],
    );
    pane(0x9c091d, &[(1600, 288), (1583, 489), (1516, 486)]);
    pane(0xbe1c1c, &[(1595, 321), (1509, 486), (1476, 451)]);
    pane(
        0xbb2917,
        &[(1523, 494), (1587, 497), (1600, 598), (1559, 564)],
    );
    pane(0x9e1121, &[(1550, 573), (1600, 610), (1490, 750)]);

    // The inner panes stop short of the crossbar and shaft.
    pane(
        0xcc4313,
        &[(1353, 538), (1403, 487), (1446, 458), (1446, 538)],
    );
    pane(0xc74010, &[(1469, 458), (1541, 538), (1469, 538)]);
    pane(
        0xbc2a10,
        &[(1359, 560), (1446, 560), (1446, 657), (1399, 690)],
    );
    pane(
        0xd04113,
        &[(1469, 560), (1544, 560), (1515, 650), (1469, 684)],
    );
    pane(0xce3714, &[(1403, 698), (1446, 666), (1446, 778)]);
    pane(0xad1214, &[(1469, 694), (1511, 662), (1469, 789)]);

    // Light through the glass falls off towards the lower left. A little grain
    // keeps the broad red field from showing bands when projected.
    let mut seed = 17u32;
    for (index, pixel) in data.chunks_exact_mut(4).enumerate() {
        let x = (index % W) as f32 / W as f32;
        let y = (index / W) as f32 / H as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let grain = (seed >> 29) as f32 - 3.5;
        let light = 0.76 + 0.09 * x + 0.14 * (1. - y);
        for channel in &mut pixel[..3] {
            *channel = (*channel as f32 * light + grain) as u8;
        }
    }
    let pixels = Pixels::new();
    pixels.set(W as u32, H as u32, data);
    pixels
}
