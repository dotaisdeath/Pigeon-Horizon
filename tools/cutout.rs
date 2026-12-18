//! Offline rotoscoping for the paired balcony and green-screen videos.
//! The green version is a guide only. All displayed pixels come from the full clip.
use std::{
    fs,
    io::{BufWriter, Write},
};
const W: usize = 594;
const H: usize = 672;
const SIZE: usize = W * H * 3;
const GW: usize = 320;
const GH: usize = 512;
const GUIDE: usize = GW * GH * 3;
const COUNT: usize = 178;
const LEFT: usize = 124;
const TOP: usize = 56;
const WIDTH: usize = 504;
const HEIGHT: usize = 900;
type Point = (i32, i32);
fn pixel(src: &[u8], x: usize, y: usize) -> [u8; 3] {
    let n = 3 * (y * W + x);
    [src[n], src[n + 1], src[n + 2]]
}
fn key(g: &[u8], x: usize, y: usize) -> [u8; 3] {
    let gx = (x as f32 * 0.846 - 91.4).round().clamp(0., 319.) as usize;
    let gy = (y as f32 * 0.846 - 52.).round().clamp(0., 511.) as usize;
    let n = 3 * (gy * GW + gx);
    [g[n], g[n + 1], g[n + 2]]
}
fn keyed([r, g, b]: [u8; 3]) -> bool {
    g as i32 - (r.max(b) as i32) < 70
}
fn delta(a: [u8; 3], b: [u8; 3]) -> i32 {
    (0..3).map(|i| a[i].abs_diff(b[i]) as i32).sum()
}
// Match motion instead of assuming that two encoders kept the same frame rate.
fn align(raw: &[u8], g: &[u8], n: usize, prev: usize) -> usize {
    let t = (n as f32 * 2.235).round() as usize;
    let end = raw.len() / SIZE - 1;
    let mut best = (i32::MAX, prev);
    for f in prev.max(t.saturating_sub(7)).min(end)..=(t + 8).min(end) {
        let s = &raw[f * SIZE..];
        let mut cost = 0;
        for y in (70..503).step_by(4) {
            for x in (143..441).step_by(4) {
                let a = key(g, x, y);
                if keyed(a) {
                    cost += delta(a, pixel(s, x, y)).min(240);
                }
            }
        }
        cost += 120 * f.abs_diff(t) as i32;
        best = best.min((cost, f));
    }
    best.1
}
// The stationary portions below the sleeves were traced in the balcony clip.
// Curves follow the toes around the rail, leaving the wall bracket and rail out.
fn spline(shape: &[Point]) -> Vec<(f32, f32)> {
    let len = shape.len();
    let mut path = Vec::new();
    for i in 0..len {
        let [a, b, c, d] = [len - 1, 0, 1, 2].map(|j| shape[(i + j) % len]);
        for s in 0..12 {
            let t = s as f32 / 12.;
            let curve = |a: i32, b: i32, c: i32, d: i32| {
                let (a, b, c, d) = (a as f32, b as f32, c as f32, d as f32);
                b + 0.5
                    * t
                    * ((c - a) + t * ((2. * a - 5. * b + 4. * c - d) + t * (3. * (b - c) + d - a)))
            };
            path.push((curve(a.0, b.0, c.0, d.0), curve(a.1, b.1, c.1, d.1)));
        }
    }
    path
}
fn trace(mask: &mut [u8], points: &[Point]) {
    let path = spline(points);
    let mut xs = vec![];
    for y in 0..H {
        xs.clear();
        let fy = y as f32 + 0.5;
        for (&(x1, y1), &(x2, y2)) in path.iter().zip(path.iter().cycle().skip(1)) {
            if (y1 > fy) != (y2 > fy) {
                xs.push(x1 + (x2 - x1) * (fy - y1) / (y2 - y1));
            }
        }
        xs.sort_by(f32::total_cmp);
        for span in xs.chunks_exact(2) {
            mask[y * W + span[0].round() as usize..y * W + span[1].round() as usize].fill(255);
        }
    }
}
fn silhouette() -> Vec<u8> {
    let mut m = vec![0; W * H];
    trace(
        &mut m,
        &[
            (196, 322),
            (226, 251),
            (255, 237),
            (280, 283),
            (326, 323),
            (349, 361),
            (363, 415),
            (375, 445),
            (389, 475),
            (403, 508),
            (415, 531),
            (427, 547),
            (441, 563),
            (452, 575),
            (441, 576),
            (418, 575),
            (396, 573),
            (374, 570),
            (352, 565),
            (334, 571),
            (321, 575),
            (314, 573),
            (301, 558),
            (289, 546),
            (276, 550),
            (262, 546),
            (245, 534),
            (223, 513),
            (205, 493),
            (195, 478),
            (173, 462),
            (159, 441),
            (162, 394),
            (177, 351),
        ],
    );
    trace(
        &mut m,
        &[
            (265, 539),
            (289, 543),
            (287, 549),
            (273, 563),
            (271, 571),
            (289, 572),
            (295, 574),
            (297, 577),
            (292, 577),
            (282, 580),
            (267, 582),
            (264, 585),
            (264, 593),
            (265, 601),
            (260, 596),
            (255, 592),
            (253, 586),
            (245, 588),
            (231, 593),
            (216, 598),
            (212, 601),
            (213, 610),
            (209, 605),
            (209, 596),
            (216, 592),
            (231, 585),
            (216, 586),
            (201, 586),
            (195, 586),
            (189, 589),
            (192, 581),
            (201, 577),
            (225, 577),
            (240, 577),
            (250, 572),
            (259, 562),
            (263, 552),
        ],
    );
    trace(
        &mut m,
        &[
            (342, 538),
            (360, 539),
            (359, 550),
            (352, 563),
            (351, 575),
            (362, 594),
            (372, 609),
            (376, 619),
            (377, 627),
            (372, 617),
            (368, 614),
            (356, 599),
            (344, 584),
            (337, 594),
            (327, 612),
            (322, 622),
            (317, 624),
            (313, 631),
            (310, 641),
            (309, 634),
            (312, 622),
            (319, 605),
            (323, 598),
            (313, 605),
            (301, 612),
            (295, 614),
            (289, 621),
            (291, 613),
            (297, 607),
            (309, 598),
            (322, 588),
            (334, 577),
            (339, 563),
        ],
    );
    m
}

// The left cuff passes over the wall. The key can include a whole patch of
// plaster during this motion. Trace its underside at 10-pixel intervals and
// interpolate the recorded poses, independently of the colour of the wall.
fn cuff(n: usize, x: usize) -> f32 {
    const KEYS: &[(usize, [i32; 12])] = &[
        (
            0,
            [454, 470, 478, 482, 482, 488, 498, 509, 519, 529, 537, 544],
        ),
        (
            16,
            [451, 468, 477, 481, 482, 488, 498, 509, 519, 529, 537, 544],
        ),
        (
            25,
            [464, 476, 482, 484, 484, 489, 498, 509, 519, 529, 537, 544],
        ),
        (
            31,
            [465, 477, 482, 484, 485, 489, 498, 509, 519, 529, 537, 544],
        ),
        (
            33,
            [466, 477, 484, 487, 491, 493, 498, 509, 519, 529, 537, 544],
        ),
        (
            34,
            [467, 478, 484, 488, 492, 496, 501, 509, 519, 529, 537, 544],
        ),
        (
            35,
            [471, 483, 490, 493, 496, 500, 504, 511, 519, 529, 537, 544],
        ),
        (
            36,
            [471, 484, 492, 498, 501, 504, 508, 513, 520, 529, 537, 544],
        ),
        (
            37,
            [473, 486, 495, 502, 507, 509, 513, 520, 527, 533, 539, 544],
        ),
        (
            39,
            [474, 486, 496, 504, 508, 511, 516, 523, 530, 536, 541, 545],
        ),
        (
            41,
            [474, 486, 496, 503, 507, 510, 515, 522, 529, 535, 540, 545],
        ),
        (
            43,
            [474, 486, 495, 501, 503, 506, 511, 518, 525, 531, 536, 544],
        ),
        (
            44,
            [474, 486, 495, 500, 503, 506, 510, 517, 524, 531, 536, 544],
        ),
        (
            45,
            [471, 483, 491, 496, 500, 503, 508, 515, 522, 529, 537, 544],
        ),
        (
            46,
            [468, 480, 486, 491, 494, 498, 503, 510, 519, 529, 537, 544],
        ),
        (
            47,
            [465, 475, 481, 486, 490, 494, 500, 509, 519, 529, 537, 544],
        ),
        (
            49,
            [461, 473, 480, 484, 485, 489, 498, 509, 519, 529, 537, 544],
        ),
        (
            80,
            [462, 474, 482, 484, 485, 490, 498, 509, 519, 529, 537, 544],
        ),
        (
            91,
            [464, 476, 482, 486, 489, 493, 499, 509, 519, 529, 537, 544],
        ),
        (
            96,
            [462, 474, 482, 485, 486, 490, 498, 509, 519, 529, 537, 544],
        ),
        (
            130,
            [463, 474, 482, 485, 485, 490, 498, 509, 519, 529, 537, 544],
        ),
        (
            136,
            [465, 475, 482, 485, 487, 491, 499, 509, 519, 529, 537, 544],
        ),
        (
            141,
            [466, 476, 483, 486, 490, 495, 499, 509, 519, 529, 537, 544],
        ),
        (
            146,
            [461, 473, 480, 484, 485, 489, 498, 509, 519, 529, 537, 544],
        ),
        (
            177,
            [459, 471, 478, 482, 483, 489, 498, 509, 519, 529, 537, 544],
        ),
    ];
    let i = KEYS.partition_point(|(t, _)| *t < n).max(1);
    let (a, v) = KEYS[i - 1];
    let (b, w) = KEYS[i];
    let u = (n - a) as f32 / (b - a) as f32;
    let k = (x - 150) / 10;
    let p = |j| v[j] as f32 + (w[j] - v[j]) as f32 * u;
    p(k) + (p(k + 1) - p(k)) * ((x - 150) % 10) as f32 / 10.
}
fn segment(src: &[u8], guide: &[u8], bg: &[u8], base: &[u8], n: usize) -> Vec<u8> {
    let mut m = base.to_owned();
    for y in 57..540 {
        for x in 132..442 {
            let at = y * W + x;
            let col = pixel(src, x, y);
            let [r, g, b] = col.map(i32::from);
            let d = delta(col, pixel(bg, x, y));
            let mut fg = keyed(key(guide, x, y));
            // Behind the raised hand the uncovered shutter gives us a clean
            // plate. Look for actual skin, including highlights and bent fingers.
            if x >= 288 && y < 302 {
                let skin =
                    r > 85 && (r - g > 27 && r - b > 26 || r > 171 && r - g > 11 && r - b > 14);
                let shutter = x >= 302 && y < 222;
                if shutter {
                    fg = d > 38 && r - g > 15 && r - b > 21 && r > 93;
                }
                if y >= 222 && x > y + 69 && y < 296 && (x < 386 || y < 237) {
                    let sleeve =
                        y >= 235 && x > 330 && d > 77 && r < 153 && b >= g - 3 && r - b < 26;
                    // The slats shift slightly with the camera. The two sides
                    // of a moving finger stay warm against both slat colours.
                    fg = skin && d > 22 || sleeve || (fg && d > 67 && r >= 156);
                }
                if x > y + 63 && skin && d > 39 {
                    fg = true;
                }

                if x > 388 && y >= 206 && y < 241 && r < 138 && g < 126 && r - b < 28 {
                    fg = false;
                }
                if x > y + 61
                    && y >= 222
                    && y < 275
                    && r < 167
                    && r - g < 28
                    && r - b > 4
                    && b < g + 5
                    && x < 346
                {
                    fg = false;
                }
            }

            if fg {
                m[at] = 255;
            }
        }
    }
    // A solid body behind the hands, except where the raised fingers frame
    // real openings. Discard the detached background below the moving sleeve.
    // Use a single sleeve curve where the window trim matches its colour.
    // The wrist moves inwards as the hand descends.
    let drop = ramp((cuff(n, 210) - 498.) / 16.);
    let start = if n < 20 { (20 - n) as f32 / 20. } else { 0. };
    let late = ramp((n as f32 - 50.) / 40.);
    let y150 = cuff(n, 150) - 1. - drop * 2.;
    let anchors = [
        (340., 163.),
        (360., 157. - late * 2.),
        (380., 153. - late * 3.),
        (404., 149.5 - late * 2.),
        (422., 147. + start * 2. - late * 1.6),
        (438., 145. + start * 3. - late * 1.5 + drop * 0.9),
        (
            (y150 + 440.) * 0.5,
            146. + start * 2. - late * 1.4 + drop * 0.9,
        ),
        (y150, 150.),
    ];
    for y in 341..=480 {
        let yf = y as f32;
        let j = anchors
            .partition_point(|(fy, _)| *fy < yf)
            .min(anchors.len() - 1);
        let (ay, ax) = anchors[j - 1];
        let (by, bx) = anchors[j];
        let blend = ramp((yf - 341.) / 24.);
        let row = &mut m[y * W..(y + 1) * W];
        let old = row[..205].iter().position(|&a| a > 0).unwrap_or(160) as f32;
        let edge = old * (1. - blend) + blend * (ax + (bx - ax) * (yf - ay) / (by - ay));
        for x in 132..165 {
            row[x] = if (x as f32) >= edge && yf <= y150 {
                255
            } else {
                0
            };
        }
    }
    for x in 150..260 {
        let mut line = cuff(n, x);
        if x < 183 {
            line -= 2.5 * drop;
        }
        if x < 225 {
            line -= 2.2 * drop;
        }
        if x >= 195 && x < 228 && !(34..=46).contains(&n) {
            line -= 1.2 * (1. - ((x as f32 - 211.) / 17.).powi(2));
        }
        let end = line.round() as usize;
        for y in y150.floor() as usize..551 {
            m[y * W + x] = if y < end { 255 } else { 0 };
        }
    }
    for y in 481..550 {
        m[y * W + 132..y * W + 150].fill(0);
    }
    // Keep the entire torso opaque even if the chroma guide has holes.
    for y in 132..476 {
        let row = &mut m[y * W..(y + 1) * W];
        let right = if y < 246 {
            286
        } else if y < 305 {
            y + 39
        } else {
            367
        };
        if let (Some(a), Some(b)) = (
            row[..right].iter().position(|&v| v > 0),
            row[..right].iter().rposition(|&v| v > 0),
        ) {
            row[a..=b].fill(255);
        }
    }
    // When the right arm is raised, the window grille shows between
    // elbow and wing. Fit the bottom of the sleeve from its unobscured side.
    let bottom = (404..482).find(|&y| m[y * W + 400] == 0).unwrap_or(482) as f32;
    if bottom < 461. {
        let cx = 393. - 0.34 * (bottom - 436.);
        let cy = bottom + 0.026 * (400. - cx).powi(2);
        for x in 366..400 {
            let stop = cy - 0.032 * (x as f32 - cx).powi(2);
            for y in 405..477 {
                let wing = 361. + 0.41 * (y as f32 - 404.);
                if y as f32 > stop && x as f32 > wing {
                    m[y * W + x] = 0;
                }
            }
        }
    }
    // The thumb crosses the vertical window frame for four poses. Preserve
    // both contours by tracing just the negative space, including the sill.
    if (119..=122).contains(&n) {
        let lines = if n <= 120 {
            [
                (173, 284, 298),
                (186, 289, 298),
                (200, 290, 300),
                (208, 291, 299),
                (218, 292, 304),
                (228, 298, 314),
                (243, 308, 321),
                (256, 319, 324),
            ]
        } else {
            [
                (173, 284, 299),
                (186, 289, 300),
                (200, 290, 306),
                (208, 291, 311),
                (218, 292, 319),
                (228, 298, 324),
                (243, 308, 330),
                (256, 319, 349),
            ]
        };
        for ab in lines.windows(2) {
            let [(a, l, r), (b, l2, r2)]: [(usize, usize, i32); 2] = [ab[0], ab[1]];
            for y in a..b {
                let x0 = l + (y - a) * (l2 - l) / (b - a);
                let x1 = r as i32 + (y - a) as i32 * (r2 as i32 - r as i32) / (b - a) as i32;
                m[y * W + x0..y * W + x1 as usize].fill(0);
            }
        }
    }
    if n >= 173 {
        for y in 210..244 {
            m[y * W + 410..y * W + 432].fill(0);
        }
    }
    // One connected component, with flood fill from the exterior to close
    // compression pinholes. Preserve the openings inside the OK gestures.
    let mut out = vec![0; W * H];
    let mut stack = vec![320 * W + 260];
    while let Some(i) = stack.pop() {
        if out[i] != 0 || m[i] == 0 {
            continue;
        }
        out[i] = 255;
        stack.extend_from_slice(&[i - 1, i + 1, i - W, i + W]);
    }
    let mut hole = Vec::new();
    for y in 66..650 {
        for x in 130..457 {
            let i = y * W + x;
            if out[i] != 0 {
                continue;
            }
            stack.push(i);
            hole.clear();
            while let Some(j) = stack.pop() {
                if out[j] != 0 {
                    continue;
                }
                out[j] = 1;
                hole.push(j);
                if j % W > 125 && j % W < 458 && j / W > 60 && j / W < 653 {
                    stack.extend_from_slice(&[j - 1, j + 1, j - W, j + W]);
                }
            }
            if hole.len() <= 26
                || (n == 81 && hole.len() < 700)
                || (hole.len() < 1100 && y > 295 && y < 525)
            {
                for &j in &hole {
                    out[j] = 255;
                }
            }
        }
    }
    for a in &mut out {
        if *a == 1 {
            *a = 0;
        }
    }
    // The tiny triangular gap in the closing gesture alternates between
    // white and black shutter slats, too small for the colour test alone.
    if n >= 174 {
        let dx = if n == 174 { -3 } else { 0 };
        let dy = if n == 174 { 5 } else { 0 };
        for y in 163..174 {
            let w = (y - 163) as i32;
            for x in 380 + dx - w / 2..=380 + dx + w / 2 {
                out[(y + dy) * W + x as usize] = 0;
            }
        }
    }
    out
}

// Gaussian coverage field sampled continuously at the output pixel centres.
// Use a smaller radius around nails and fingertips than around the large curves.
fn smooth(mask: &[u8], sigma: f32) -> Vec<f32> {
    let kernel: Vec<f32> = (-6..=6)
        .map(|d| (-0.5 * (d as f32 / sigma).powi(2)).exp())
        .collect();
    let scale = 1. / kernel.iter().sum::<f32>();
    let mut temp = vec![0.; W * H];
    let mut out = vec![0.; W * H];
    for y in 46..661 {
        for x in 116..470 {
            let i = y * W + x;
            temp[i] = kernel
                .iter()
                .enumerate()
                .map(|(k, w)| *w * mask[i + k - 6] as f32)
                .sum::<f32>()
                * scale
                / 255.;
        }
    }
    for y in 53..657 {
        for x in 116..470 {
            let i = y * W + x;
            out[i] = kernel
                .iter()
                .enumerate()
                .map(|(k, w)| *w * temp[i + k * W - 6 * W])
                .sum::<f32>()
                * scale;
        }
    }
    out
}
fn bilerp(x: f32, y: f32, f: impl Fn(usize) -> f32) -> f32 {
    let i = y as usize * W + x as usize;
    let (a, b) = (x.fract(), y.fract());
    let line = |i| f(i) * (1. - a) + f(i + 1) * a;
    line(i) * (1. - b) + line(i + W) * b
}
fn ramp(t: f32) -> f32 {
    let v = t.clamp(0., 1.);
    v * v * (3. - 2. * v)
}
fn render(src: &[u8], fixed: &[u8], mask: &[u8]) -> Vec<u8> {
    let broad = smooth(mask, 2.75);
    let fine = smooth(mask, 1.62);
    let mut frame = vec![0; WIDTH * HEIGHT * 4];
    for v in 0..HEIGHT {
        let y = TOP as f32 + (v as f32 + 0.5) / 1.5 - 0.5;
        let hold = ramp((y - 544.) / 9.);
        for u in 0..WIDTH {
            let x = LEFT as f32 + (u as f32 + 0.5) / 1.5 - 0.5;
            let narrow =
                ramp((y - 539.) / 16.).max(ramp((x - 284.) / 28.) * ramp((265. - y) / 40.));
            let field = |i: usize| broad[i] * (1. - narrow) + fine[i] * narrow;
            let q = bilerp(x, y, field);
            if q < 0.1 {
                continue;
            }
            let edge = 0.635 - 0.07 * narrow;
            let a = ramp((q - edge) / (0.52 + 0.21 * narrow) + 0.5);
            if a < 0.002 {
                continue;
            }
            // Pull only the boundary colour towards the inside along the
            // normal. Mixing balcony RGB into the alpha fringe makes halos.
            let (mut sx, mut sy) = (x, y);
            if q < 0.973 {
                let dx = bilerp(x + 1., y, field) - bilerp(x - 1., y, field);
                let dy = bilerp(x, y + 1., field) - bilerp(x, y - 1., field);
                let pull =
                    (1. - ramp((q - 0.39) / 0.58)) * (2.9 - 1.0 * narrow) / dx.hypot(dy).max(0.06);
                sx += dx * pull;
                sy += dy * pull;
            }
            let offset = 4 * (v * WIDTH + u);
            for c in 0..3 {
                let val = bilerp(sx, sy, |i| {
                    src[3 * i + c] as f32 * (1. - hold) + fixed[3 * i + c] as f32 * hold
                });
                frame[offset + c] = val.round() as u8;
            }
            frame[offset + 3] = (a * 255.).round() as u8;
        }
    }
    frame
}
fn main() {
    let raw = fs::read("qa/pigeon.rgb").unwrap();
    let guide = fs::read("qa/guide.rgb").unwrap();
    assert!(raw.len() / SIZE >= 398 && guide.len() / GUIDE >= 177);
    let base = silhouette();
    let fixed = &raw[57 * SIZE..];
    let bg = &raw[100 * SIZE..];
    let mut writer = BufWriter::new(fs::File::create("qa/pigeon.rgba").unwrap());
    let mut idx = 0;
    for n in 0..COUNT {
        let g = &guide[n.min(176) * GUIDE..];
        idx = align(&raw, g, n, idx);
        let s = &raw[idx * SIZE..];
        let mask = segment(s, g, bg, &base, n);
        writer.write_all(&render(s, fixed, &mask)).unwrap();
    }
}
