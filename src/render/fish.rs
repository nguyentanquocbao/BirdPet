use super::{Canvas, RenderParams, CANVAS_SIZE};

#[derive(Clone, Copy, PartialEq)]
enum Species {
    Common,
    Snakehead,
    Goldfish,
    Angler,
    Shark,
    Whale,
    Clown,
    Puffer,
    Koi,
    Tang,
    Angel,
    Betta,
    Squid,
    Octopus,
    Penguin,
    Starfish,
    Seahorse,
    Jellyfish,
    Crab,
    SeaTurtle,
    MantaRay,
    Axolotl,
    Narwhal,
    Nautilus,
    Diver,
    Swordfish,
    Hammerhead,
}
use Species::*;

pub const FISH_COUNT: usize = 27;
const SPECIES: [Species; FISH_COUNT] = [
    Common, Snakehead, Goldfish, Angler, Shark, Whale, Clown, Puffer, Koi, Tang, Angel, Betta,
    Squid, Octopus, Penguin, Starfish, Seahorse, Jellyfish, Crab, SeaTurtle, MantaRay, Axolotl,
    Narwhal, Nautilus, Diver, Swordfish, Hammerhead,
];
const INK: [u8; 3] = [21, 43, 66];
const PEARL: [u8; 3] = [241, 253, 250];
const SUN: [u8; 3] = [255, 209, 59];

// Clearance from the body center to the outer fin, including the swimming bob.
pub fn fish_clearance(index: usize, dorsal: bool) -> i32 {
    match (SPECIES[index % FISH_COUNT], dorsal) {
        (Squid, _) => 26,
        (Octopus | Penguin | Seahorse, _) => 30,
        (MantaRay, _) => 31,
        (Starfish, _) => 29,
        (Jellyfish, _) => 28,
        (Crab, _) => 27,
        (SeaTurtle, _) => 26,
        (Axolotl | Nautilus, _) => 25,
        (Diver, _) => 24,
        (Narwhal, _) => 22,
        (Angel, _) => 39,
        (Whale, true) => 38,
        (Angler | Shark | Swordfish | Hammerhead, true) => 33,
        (Puffer, _) => 29,
        (Betta | Shark | Hammerhead, _) => 27,
        (Snakehead, _) => 17,
        (Goldfish | Angler | Whale | Swordfish, _) => 24,
        _ => 22,
    }
}

fn eye(c: &mut Canvas, x: f32, y: f32, blink: bool) {
    if blink {
        c.fill_capsule(x - 3., y, x + 3., y, 1.1, INK, 1.);
    } else {
        c.fill_ellipse_rot(x, y, 4.8, 5.4, 0., PEARL, 1.);
        c.fill_ellipse_rot(x + 0.8, y, 3.3, 4., 0., INK, 1.);
        c.fill_ellipse_rot(x + 1.6, y - 1.6, 1.3, 1.3, 0., PEARL, 1.);
    }
}

fn cephalopod(c: &mut Canvas, squid: bool, y: f32, t: f32, blink: bool) {
    let (dark, skin, light) = if squid {
        ([159, 45, 76], [250, 105, 113], [255, 193, 157])
    } else {
        ([85, 47, 143], [159, 99, 224], [231, 176, 255])
    };
    let pulse = (t * 4.).sin();
    let arms = if squid { 10 } else { 8 };
    for i in 0..arms {
        let f = i as f32 / (arms - 1) as f32;
        let side = 2. * f - 1.;
        let phase = t * 5. + i as f32 * 1.5;
        let long = squid && (i == 0 || i == arms - 1);
        let mut last = if squid {
            (39., y + side * 7.)
        } else {
            (35. + f * 28., y + 4.)
        };
        let root = last;
        for j in 1..=22 {
            let u = j as f32 / 22.;
            let ripple = (phase - 6. * u).sin() * u;
            let (x, v, r) = if squid {
                (
                    root.0 - u * if long { 31. } else { 20. + 4. * phase.sin() },
                    root.1 + u * side * 8. + 4. * ripple,
                    2.4 - 1.4 * u,
                )
            } else {
                (
                    root.0 + side * 15. * u + 4. * ripple,
                    root.1 + 15. * (u * 2.15).sin() + 4. * ripple,
                    4.3 - 2.3 * u,
                )
            };
            c.fill_capsule(last.0, last.1, x, v, r + 0.8, dark, 1.);
            c.fill_capsule(last.0, last.1, x, v, r, skin, 1.);
            if !squid && j % 5 == 0 {
                c.fill_ellipse_rot(x, v + r * 0.55, 1.25, 1., 0., light, 1.);
            }
            last = (x, v);
        }
        if long {
            c.fill_ellipse_rot(last.0, last.1, 4., 2.2, side * 0.5, skin, 1.);
        }
    }
    if squid {
        for d in [-1., 1.] {
            c.fill_triangle((45., y), (55., y + d * (21. + pulse)), (79., y), dark, 1.);
            c.fill_triangle((48., y), (56., y + d * (18. + pulse)), (77., y), skin, 1.);
        }
        c.fill_ellipse_rot(53., y, 23., 12. + pulse, 0., dark, 1.);
        c.fill_ellipse_rot(53., y, 22., 10.8 + pulse, 0., skin, 1.);
        c.fill_ellipse_rot(55., y - 6., 12., 2., 0., light, 1.);
        eye(c, 41., y - 1., blink);
        for x in [52., 58., 64.] {
            c.fill_ellipse_rot(x, y + 3., 1.6, 1.6, 0., light, 1.);
        }
    } else {
        c.fill_ellipse_rot(49., y - 6., 19. + pulse, 18. - pulse, 0., dark, 1.);
        c.fill_ellipse_rot(49., y - 6., 17.8 + pulse, 16.8 - pulse, 0., skin, 1.);
        c.fill_ellipse_rot(42., y - 17., 6., 2.4, -0.4, light, 0.9);
        for x in [45., 59.] {
            eye(c, x, y - 6., blink);
            c.fill_ellipse_rot(x, y + 1., 3., 1.5, 0., [255, 158, 197], 1.);
        }
        c.stroke_circle(52., y + 2., 2.5, 1.3, dark);
    }
}

fn penguin(c: &mut Canvas, y: f32, t: f32, blink: bool) {
    let flap = (t * 5.).sin();
    let orange = [255, 145, 34];
    for d in [-1., 1.] {
        c.fill_ellipse_rot(16., y + d * (5. + flap * 2.), 9., 3., -d * 0.4, orange, 1.);
    }
    c.fill_ellipse_rot(42., y, 25., 16., -0.12, INK, 1.);
    c.fill_ellipse_rot(46., y + 5., 20., 10., -0.15, PEARL, 1.);
    c.fill_ellipse_rot(61., y - 8., 15., 15., 0., INK, 1.);
    c.fill_ellipse_rot(65., y - 5., 10., 10., 0., PEARL, 1.);
    c.fill_triangle((72., y - 10.), (84., y - 6.), (72., y - 3.), orange, 1.);
    c.fill_triangle((72., y - 10.), (84., y - 6.), (72., y - 7.), SUN, 1.);
    eye(c, 65., y - 10., blink);
    c.fill_ellipse_rot(64., y - 3., 3., 1.6, 0., [255, 176, 149], 1.);
    let a = -0.35 + 0.72 * flap;
    c.fill_ellipse_rot(
        48. - 11. * a.cos(),
        y - 11. * a.sin(),
        16.,
        5.5,
        a,
        [35, 61, 92],
        1.,
    );
    c.fill_ellipse_rot(
        48. - 12. * a.cos(),
        y - 12. * a.sin() - 2.,
        11.,
        1.3,
        a,
        [76, 109, 140],
        1.,
    );
}

fn starfish(c: &mut Canvas, y: f32, t: f32, blink: bool) {
    let dark = [156, 46, 40];
    let body = [255, 114, 76];
    let light = [255, 168, 128];
    let dot = [255, 229, 138];
    let cx = 45.;
    let spin = (t * 1.3).sin() * 0.25 - 0.12;
    let arm_tip = |i: usize| {
        let a = spin + i as f32 * std::f32::consts::TAU / 5. - std::f32::consts::FRAC_PI_2;
        let r = 23. + (t * 3.5 + i as f32 * 1.4).sin() * 1.4;
        (a, r)
    };
    for pass in 0..2 {
        let (pad, col) = if pass == 0 { (1.4, dark) } else { (0., body) };
        for i in 0..5 {
            let (a, r) = arm_tip(i);
            let (sa, ca) = a.sin_cos();
            for j in 0..=8 {
                let u = j as f32 / 8.;
                let rad = 9.5 - 5.8 * u + pad;
                c.fill_circle(cx + ca * r * u, y + sa * r * u, rad, col, 1.);
            }
        }
        c.fill_circle(cx, y, 12.5 + pad, col, 1.);
    }
    for i in 0..5 {
        let (a, r) = arm_tip(i);
        let (sa, ca) = a.sin_cos();
        for &(u, rad) in &[(0.45, 2.2), (0.72, 1.7), (0.91, 1.1)] {
            c.fill_circle(cx + ca * r * u, y + sa * r * u, rad, dot, 1.);
        }
    }
    c.fill_ellipse_rot(cx - 2., y - 6., 6., 3., -0.2, light, 0.55);
    for dx in [-6., 6.] {
        eye(c, cx + dx, y - 2., blink);
        c.fill_ellipse_rot(cx + dx, y + 4.5, 2.6, 1.4, 0., [255, 178, 198], 0.9);
    }
    c.fill_capsule(cx - 3.2, y + 4.2, cx, y + 6., 1.0, dark, 1.);
    c.fill_capsule(cx, y + 6., cx + 3.2, y + 4.2, 1.0, dark, 1.);
}

fn seahorse(c: &mut Canvas, y: f32, t: f32, blink: bool) {
    let dark = [148, 76, 20];
    let body = [255, 178, 52];
    let belly = [255, 234, 158];
    let fin = [255, 126, 74];
    let sway = (t * 3.5).sin();
    let flutter = (t * 14.).sin();

    // Fluttering dorsal fin on the back
    c.fill_triangle(
        (36., y - 2.),
        (24. + flutter * 2.5, y - 5. + flutter * 2.),
        (25. + flutter * 2., y + 6. + flutter * 2.),
        dark,
        1.,
    );
    c.fill_triangle(
        (36., y - 1.),
        (26. + flutter * 2.5, y - 3.5 + flutter * 2.),
        (27. + flutter * 2., y + 4.5 + flutter * 2.),
        fin,
        1.,
    );

    // Coronet spikes on head
    for &(ox, oy, tx, ty) in &[
        (43., -22., 37., -28.),
        (47., -23., 46., -30.),
        (51., -21., 54., -27.),
    ] {
        c.fill_capsule(ox, y + oy, tx, y + ty, 2.1, dark, 1.);
        c.fill_capsule(ox, y + oy, tx, y + ty, 1.2, fin, 1.);
    }

    // S-curve spine + curled prehensile tail
    let spine: [(f32, f32, f32); 13] = [
        (47., y - 16., 9.0),
        (42., y - 10., 6.4),
        (39., y - 4., 7.0),
        (43., y + 2., 9.5),
        (44., y + 8., 8.5),
        (41., y + 14., 6.2),
        (40. + sway * 1.2, y + 19., 4.8),
        (43. + sway * 1.8, y + 23.5, 4.0),
        (49. + sway * 2.2, y + 24.5, 3.4),
        (54. + sway * 2.4, y + 22.0, 2.8),
        (55.5 + sway * 2.4, y + 17.5, 2.3),
        (52. + sway * 2.2, y + 15.0, 1.9),
        (49. + sway * 2.0, y + 16.5, 1.5),
    ];
    for pass in 0..2 {
        let (pad, col) = if pass == 0 { (1.4, dark) } else { (0., body) };
        // Snout
        c.fill_capsule(52., y - 15., 66., y - 13.5, 3.2 + pad, col, 1.);
        c.fill_ellipse_rot(67., y - 13.5, 2.2 + pad * 0.6, 4.2 + pad * 0.6, 0.1, col, 1.);
        for w in spine.windows(2) {
            let (x0, y0, r0) = w[0];
            let (x1, y1, r1) = w[1];
            c.fill_capsule(x0, y0, x1, y1, (r0 + r1) * 0.5 + pad, col, 1.);
        }
        for &(sx, sy, sr) in &spine {
            c.fill_circle(sx, sy, sr + pad, col, 1.);
        }
    }

    // Belly highlight and segmented ridges
    c.fill_ellipse_rot(48., y + 4., 5.2, 8.8, -0.1, belly, 1.);
    for i in 0..5 {
        let ry = y - 2. + i as f32 * 3.4;
        let rx = 46. + (i as f32 * 0.65).sin() * 2.5;
        c.fill_capsule(rx - 4., ry, rx + 4.5, ry - 0.8, 0.85, dark, 0.65);
    }

    eye(c, 50., y - 16.5, blink);
    c.fill_ellipse_rot(51., y - 11.5, 2.4, 1.3, 0., [255, 134, 128], 0.9);

    // Rising bubble from snout
    let u = (t * 0.7).fract();
    c.stroke_circle(
        71. + 2. * (u * 6.).sin(),
        y - 14. - 22. * u,
        1.1 + 1.8 * u,
        0.8,
        [153, 231, 255],
    );
}

fn jellyfish(c: &mut Canvas, y: f32, t: f32, blink: bool) {
    let dark = [132, 42, 148];
    let bell = [248, 124, 224];
    let glow = [142, 238, 255];
    let pulse = (t * 3.8).sin();

    // Trailing glowing tentacles (swimming bell-first to the right)
    for i in 0..7 {
        let f = i as f32 / 6.;
        let side = 2. * f - 1.;
        let thick = i == 2 || i == 4;
        let phase = t * 5.2 + i as f32 * 1.3;
        let mut last = (46., y + side * 12.);
        let len = if thick { 32. } else { 36. - side.abs() * 8. };
        for j in 1..=16 {
            let u = j as f32 / 16.;
            let ripple = (phase - 5.5 * u).sin() * (2.5 + 3.5 * u);
            let x = 46. - u * len;
            let v = y + side * (12. - 3. * u) + ripple;
            let r = if thick { 2.4 - 1.3 * u } else { 1.3 - 0.6 * u };
            let col = if thick { bell } else { glow };
            c.fill_capsule(last.0, last.1, x, v, r + 0.6, dark, 0.55);
            c.fill_capsule(last.0, last.1, x, v, r, col, 0.85);
            last = (x, v);
        }
    }

    // Outer translucent glow
    let rx = 16.5 - pulse * 2.2;
    let ry = 18.5 + pulse * 2.4;
    c.fill_ellipse_rot(56., y, rx + 5., ry + 4., 0., glow, 0.22);

    // Scalloped bell rim
    for i in -2..=2 {
        let sy = y + i as f32 * (ry * 0.36);
        c.fill_circle(46.5, sy, 4.4, dark, 1.);
        c.fill_circle(46.5, sy, 3.2, bell, 0.92);
    }

    // Main bell dome
    c.fill_ellipse_rot(56., y, rx + 1.4, ry + 1.4, 0., dark, 1.);
    c.fill_ellipse_rot(56., y, rx, ry, 0., bell, 0.9);
    c.fill_ellipse_rot(54., y, rx * 0.62, ry * 0.66, 0., glow, 0.45);
    c.fill_ellipse_rot(62., y - ry * 0.48, 5.5, 2.2, 0.55, PEARL, 0.85);

    // Cute face on the bell
    for dy in [-5.5, 5.5] {
        eye(c, 59., y + dy, blink);
    }
    c.fill_ellipse_rot(54., y - 9.5, 1.6, 2.6, 0., [255, 174, 214], 0.9);
    c.fill_ellipse_rot(54., y + 9.5, 1.6, 2.6, 0., [255, 174, 214], 0.9);
    c.fill_capsule(54.5, y - 2.2, 53., y, 0.9, dark, 1.);
    c.fill_capsule(53., y, 54.5, y + 2.2, 0.9, dark, 1.);
}

fn crab(c: &mut Canvas, y: f32, t: f32, blink: bool) {
    let dark = [138, 28, 28];
    let shell = [236, 66, 52];
    let light = [255, 134, 102];
    let belly = [255, 208, 168];
    let cx = 44.;
    let cy = y + 4.;
    let snap = (t * 4.5).sin().abs();

    // 3 pairs of scuttling legs
    for side in [-1., 1.] {
        for i in 0..3 {
            let phase = (t * 7. + i as f32 * 1.4 + side).sin() * 2.5;
            let bx = cx + side * (14. + i as f32 * 2.);
            let by = cy + 3. + i as f32 * 3.5;
            let kx = bx + side * (10. + i as f32 * 1.5);
            let ky = by - 2. + i as f32 * 2. + phase;
            let fx = kx + side * 6.;
            let fy = ky + 7. - phase * 0.5;
            c.fill_capsule(bx, by, kx, ky, 2.7, dark, 1.);
            c.fill_capsule(kx, ky, fx, fy, 2.3, dark, 1.);
            c.fill_capsule(bx, by, kx, ky, 1.7, shell, 1.);
            c.fill_capsule(kx, ky, fx, fy, 1.3, shell, 1.);
        }
    }

    // Raised arms & snapping pincers
    for side in [-1., 1.] {
        let shx = cx + side * 16.;
        let shy = cy - 4.;
        let ex = cx + side * 24.;
        let ey = cy - 15. - snap * 2.;
        c.fill_capsule(shx, shy, ex, ey, 3.6, dark, 1.);
        c.fill_capsule(shx, shy, ex, ey, 2.4, shell, 1.);
        // Pincer halves
        let open = 0.25 + snap * 0.35;
        let base_a = if side > 0. { -1.1 } else { std::f32::consts::PI + 1.1 };
        for d in [-1., 1.] {
            let a = base_a + d * open;
            let px = ex + a.cos() * 7.;
            let py = ey + a.sin() * 7.;
            c.fill_ellipse_rot(px, py, 7.5, 4.2, a, dark, 1.);
            c.fill_ellipse_rot(px, py, 6.2, 3.0, a, shell, 1.);
        }
    }

    // Eyestalks
    for side in [-1., 1.] {
        let ex = cx + side * 8.5;
        c.fill_capsule(ex, cy - 9., ex + side * 1.5, cy - 17., 2.6, dark, 1.);
        c.fill_capsule(ex, cy - 9., ex + side * 1.5, cy - 17., 1.6, shell, 1.);
    }

    // Plump shell
    c.fill_ellipse_rot(cx, cy, 20.5, 13.5, 0., dark, 1.);
    c.fill_ellipse_rot(cx, cy, 19., 12., 0., shell, 1.);
    c.fill_ellipse_rot(cx, cy + 5., 14.5, 6.2, 0., belly, 1.);
    c.fill_ellipse_rot(cx - 5., cy - 6.5, 6.5, 2.4, -0.25, light, 0.75);

    // Eyes on stalks + cute cheeks & smile
    for side in [-1., 1.] {
        let ex = cx + side * 10.;
        eye(c, ex, cy - 18., blink);
        c.fill_ellipse_rot(cx + side * 9., cy + 1., 3., 1.6, 0., [255, 166, 178], 0.9);
    }
    c.fill_capsule(cx - 4., cy + 2., cx, cy + 4.2, 1.0, dark, 1.);
    c.fill_capsule(cx, cy + 4.2, cx + 4., cy + 2., 1.0, dark, 1.);
}

fn sea_turtle(c: &mut Canvas, y: f32, t: f32, blink: bool) {
    let dark = [28, 76, 52];
    let skin = [118, 198, 122];
    let shell = [58, 142, 86];
    let scute = [156, 208, 102];
    let belly = [238, 224, 152];
    let flap = (t * 3.6).sin();

    // Far front flipper (behind body)
    let far_a = -0.3 + flap * 0.45;
    c.fill_ellipse_rot(
        53. + 6. * far_a.cos(),
        y + 5. + 8. * far_a.sin(),
        12.,
        4.5,
        far_a,
        dark,
        1.,
    );

    // Tail & hind flipper
    c.fill_triangle((22., y + 1.), (13., y + 4.), (23., y + 6.), dark, 1.);
    c.fill_triangle((22., y + 2.), (15., y + 4.), (23., y + 5.), skin, 1.);
    let hind_a = 0.4 - flap * 0.35;
    c.fill_ellipse_rot(24., y + 10. - flap * 2., 9., 4.2, hind_a, dark, 1.);
    c.fill_ellipse_rot(24., y + 10. - flap * 2., 7.8, 3.1, hind_a, skin, 1.);

    // Neck & head
    c.fill_capsule(55., y + 1., 65., y - 3., 6.2, dark, 1.);
    c.fill_capsule(55., y + 1., 65., y - 3., 5.0, skin, 1.);
    c.fill_ellipse_rot(67., y - 4., 9.8, 8.2, -0.1, dark, 1.);
    c.fill_ellipse_rot(67., y - 4., 8.5, 7.0, -0.1, skin, 1.);

    // Plastron (belly) & domed shell
    c.fill_ellipse_rot(41., y + 6.5, 19.5, 6.8, 0.04, dark, 1.);
    c.fill_ellipse_rot(41., y + 6.5, 18.2, 5.5, 0.04, belly, 1.);
    c.fill_ellipse_rot(40., y - 2.5, 20.5, 13.5, -0.05, dark, 1.);
    c.fill_ellipse_rot(40., y - 2.5, 19.2, 12.2, -0.05, shell, 1.);

    // Shell scute patches
    for &(sx, sy, rx, ry) in &[
        (40., -7.5, 6.2, 4.2),
        (29., -2.5, 5.2, 4.0),
        (51., -2.5, 5.2, 4.0),
        (40., 0.5, 6.5, 3.6),
    ] {
        c.fill_ellipse_rot(sx, y + sy, rx + 0.9, ry + 0.9, 0., dark, 0.7);
        c.fill_ellipse_rot(sx, y + sy, rx, ry, 0., scute, 0.9);
    }

    // Near front flipper flapping gracefully
    let near_a = 0.55 - flap * 0.55;
    let fx = 49. - 10. * near_a.cos();
    let fy = y + 7. + 10. * near_a.sin();
    c.fill_ellipse_rot(fx, fy, 15., 5.6, -near_a, dark, 1.);
    c.fill_ellipse_rot(fx, fy, 13.6, 4.3, -near_a, skin, 1.);

    // Face
    eye(c, 69., y - 6., blink);
    c.fill_ellipse_rot(68., y - 0.5, 2.4, 1.3, 0., [255, 166, 158], 0.85);
    c.fill_capsule(69., y - 0.5, 74.5, y - 2., 0.9, dark, 1.);
}

fn manta_ray(c: &mut Canvas, y: f32, t: f32, blink: bool) {
    let dark = [24, 46, 84];
    let body = [52, 98, 158];
    let light = [132, 186, 238];
    let belly = [224, 242, 255];
    let wing = (t * 4.2).sin();

    // Long slender whip tail
    let mut last = (32., y);
    for j in 1..=12 {
        let u = j as f32 / 12.;
        let x = 32. - 24. * u;
        let v = y + (t * 4.5 - 4. * u).sin() * 5. * u;
        c.fill_capsule(last.0, last.1, x, v, 2.2 - 1.5 * u, dark, 1.);
        last = (x, v);
    }

    // Sweeping diamond wings
    let top_tip = (37. - wing * 2., y - 25. + wing * 4.5);
    let bot_tip = (37. + wing * 2., y + 25. + wing * 4.5);
    let nose = (68., y);
    let rear = (28., y);
    for &(tip, pad, col) in &[
        (top_tip, 1.8, dark),
        (bot_tip, 1.8, dark),
        (top_tip, 0., body),
        (bot_tip, 0., body),
    ] {
        let dir = if tip.1 < y { -1. } else { 1. };
        c.fill_triangle(
            (rear.0 - pad, rear.1),
            (tip.0, tip.1 + dir * pad),
            (nose.0 + pad, nose.1),
            col,
            1.,
        );
    }

    // Cephalic horns at front
    for d in [-1., 1.] {
        c.fill_capsule(64., y + d * 4.5, 75., y + d * 7.5, 2.5, dark, 1.);
        c.fill_capsule(64., y + d * 4.5, 75., y + d * 7.5, 1.5, body, 1.);
    }

    // Body volume, pale belly rim & shoulder markings
    c.fill_ellipse_rot(48., y, 19., 10.5, 0., body, 1.);
    c.fill_ellipse_rot(50., y + 6.5, 13., 3.5, 0., belly, 0.85);
    for d in [-1., 1.] {
        c.fill_ellipse_rot(48., y + d * 7.5, 8.5, 3.2, -d * 0.45, light, 0.78);
    }

    eye(c, 61., y - 3.5, blink);
    c.fill_capsule(61., y + 3., 66., y + 1.5, 0.9, dark, 1.);
}

fn axolotl(c: &mut Canvas, y: f32, t: f32, blink: bool) {
    let dark = [166, 62, 108];
    let skin = [255, 182, 208];
    let belly = [255, 224, 236];
    let gill = [236, 64, 132];
    let wave = (t * 4.8).sin();

    // Wavy finned tail
    let mut last = (35., y + 2.);
    for j in 1..=14 {
        let u = j as f32 / 14.;
        let x = 35. - 26. * u;
        let v = y + 2. + (t * 4.8 - 4.2 * u).sin() * 5. * u;
        let fin_r = (6.8 - 4.2 * u).max(1.8);
        c.fill_capsule(last.0, last.1, x, v, fin_r, gill, 0.38);
        c.fill_capsule(last.0, last.1, x, v, (3.8 - 2.4 * u).max(1.2), dark, 1.);
        c.fill_capsule(last.0, last.1, x, v, (2.7 - 1.8 * u).max(0.8), skin, 1.);
        last = (x, v);
    }

    // Stubby paddling legs
    for &(lx, phase) in &[(34., 0.), (49., 1.8)] {
        let kick = (t * 5. + phase).sin() * 2.5;
        c.fill_capsule(lx, y + 7., lx - 3. + kick, y + 15., 3.1, dark, 1.);
        c.fill_capsule(lx, y + 7., lx - 3. + kick, y + 15., 2.0, skin, 1.);
    }

    // Plump body
    c.fill_ellipse_rot(44., y + 2., 16.5, 9.5, 0., dark, 1.);
    c.fill_ellipse_rot(44., y + 2., 15.2, 8.2, 0., skin, 1.);
    c.fill_ellipse_rot(44., y + 5.5, 11.5, 4.0, 0., belly, 1.);

    // Feathery external gill frills (3 upper, 3 lower)
    for side in [-1., 1.] {
        for i in 0..3 {
            let base_a = side * (0.65 + i as f32 * 0.42) + std::f32::consts::PI;
            let a = base_a + (t * 4. + i as f32).sin() * 0.12;
            let gx = 54.;
            let gy = y - 1. + side * 5.;
            let tx = gx + a.cos() * 14.;
            let ty = gy + a.sin() * 14.;
            c.fill_capsule(gx, gy, tx, ty, 2.5, dark, 1.);
            c.fill_capsule(gx, gy, tx, ty, 1.6, gill, 1.);
            for k in 1..=3 {
                let u = k as f32 / 3.4;
                let px = gx + (tx - gx) * u;
                let py = gy + (ty - gy) * u;
                c.fill_circle(px, py, 2.2, gill, 0.9);
            }
        }
    }

    // Big chubby head
    c.fill_ellipse_rot(60., y - 1., 13.5, 11.8, 0., dark, 1.);
    c.fill_ellipse_rot(60., y - 1., 12.2, 10.5, 0., skin, 1.);
    c.fill_ellipse_rot(57., y - 6.5, 4.8, 2.2, -0.3, belly, 0.75);

    // Cute face & wide Axolotl smile
    eye(c, 64., y - 3.5, blink);
    c.fill_ellipse_rot(61., y + 2.5, 2.8, 1.5, 0., gill, 0.65);
    c.fill_capsule(62., y + 4., 69., y + 3.5, 1.0, dark, 1.);
    c.fill_capsule(69., y + 3.5, 71.5, y + 1.5, 0.95, dark, 1.);
    let _ = wave;
}

fn narwhal(c: &mut Canvas, y: f32, t: f32, blink: bool) {
    let dark = [42, 66, 108];
    let body = [132, 174, 224];
    let belly = [232, 246, 255];
    let spot = [86, 128, 184];
    let tusk = [255, 238, 182];
    let stripe = [208, 166, 76];
    let wave = (t * 3.5).sin();
    let ty = y + wave * 3.5;

    // Fluke tail
    c.fill_capsule(24., y + 1., 14., ty - 4., 4.2, dark, 1.);
    c.fill_capsule(24., y + 1., 14., ty - 4., 3.1, body, 1.);
    for d in [-1., 1.] {
        c.fill_ellipse_rot(13. + d * 4.5, ty - 6. + d * 1.5, 7.5, 3.2, -d * 0.55, dark, 1.);
        c.fill_ellipse_rot(13. + d * 4.5, ty - 6. + d * 1.5, 6.4, 2.3, -d * 0.55, body, 1.);
    }

    // Spiraled unicorn tusk
    c.fill_triangle((57., y - 8.), (85., y - 10.), (58., y - 1.), dark, 1.);
    c.fill_triangle((58., y - 6.8), (83., y - 9.8), (59., y - 2.2), tusk, 1.);
    for i in 0..5 {
        let sx = 62. + i as f32 * 4.0;
        let sy = y - 5.2 - i as f32 * 0.85;
        let half = 2.0 - i as f32 * 0.3;
        c.fill_capsule(sx - 0.8, sy - half, sx + 0.8, sy + half, 0.75, stripe, 0.95);
    }

    // Chubby body
    c.fill_ellipse_rot(41., y + 1., 22., 15., 0., dark, 1.);
    c.fill_ellipse_rot(41., y + 1., 20.6, 13.6, 0., body, 1.);
    c.fill_ellipse_rot(43., y + 8.5, 16.5, 6.2, 0., belly, 1.);

    // Mottled back spots
    for &(sx, sy, r) in &[(30., -5., 3.2), (38., -8., 2.6), (46., -6., 3.0), (35., -1., 2.1)] {
        c.fill_circle(sx, y + sy, r, spot, 0.75);
    }

    // Flipper
    c.fill_ellipse_rot(43., y + 10., 7.8, 3.4, -0.45 + wave * 0.2, dark, 1.);
    c.fill_ellipse_rot(43., y + 10., 6.6, 2.4, -0.45 + wave * 0.2, body, 1.);

    // Face
    eye(c, 54., y - 1., blink);
    c.fill_ellipse_rot(52., y + 4., 2.6, 1.4, 0., [255, 172, 192], 0.9);
    c.fill_capsule(54., y + 5.5, 59., y + 3.8, 0.95, dark, 1.);
}

fn nautilus(c: &mut Canvas, y: f32, t: f32, blink: bool) {
    let dark = [104, 48, 30];
    let shell = [248, 236, 210];
    let stripe = [208, 96, 46];
    let flesh = [255, 198, 162];
    let hood = [194, 86, 52];

    // Wiggling tentacles peeking out to the right
    for i in 0..6 {
        let f = i as f32 / 5.;
        let side = 2. * f - 1.;
        let mut last = (57., y + 2. + side * 6.5);
        for j in 1..=8 {
            let u = j as f32 / 8.;
            let x = 57. + u * (19. - side.abs() * 4.);
            let v = y + 2. + side * (6.5 + 3. * u) + (t * 5. + i as f32 * 1.1 - 3.5 * u).sin() * 2.5 * u;
            c.fill_capsule(last.0, last.1, x, v, 2.3 - 1.1 * u, dark, 1.);
            c.fill_capsule(last.0, last.1, x, v, 1.4 - 0.7 * u, flesh, 1.);
            last = (x, v);
        }
    }

    // Soft face & hood
    c.fill_ellipse_rot(57., y + 1., 8.5, 9.5, 0., dark, 1.);
    c.fill_ellipse_rot(57., y + 1., 7.3, 8.3, 0., flesh, 1.);
    c.fill_ellipse_rot(58., y - 8.5, 9.5, 4.8, 0.25, dark, 1.);
    c.fill_ellipse_rot(58., y - 8.5, 8.2, 3.6, 0.25, hood, 1.);

    // Striped spiral shell
    let cx = 39.;
    let cy = y - 2.;
    c.fill_circle(cx, cy, 20.5, dark, 1.);
    c.fill_circle(cx, cy, 19.0, shell, 1.);
    for i in 0..9 {
        let a = -2.6 + i as f32 * 0.56;
        let x1 = cx + a.cos() * 17.8;
        let y1 = cy + a.sin() * 17.8;
        let xm = cx + (a + 0.16).cos() * 10.5;
        let ym = cy + (a + 0.16).sin() * 10.5;
        c.fill_capsule(cx + 2., cy + 2., xm, ym, 1.8, stripe, 0.9);
        c.fill_capsule(xm, ym, x1, y1, 2.2, stripe, 0.9);
    }
    // Inner spiral umbilicus
    c.fill_circle(cx + 2., cy + 2., 7.5, dark, 1.);
    c.fill_circle(cx + 2., cy + 2., 6.1, shell, 1.);
    c.fill_circle(cx + 2.5, cy + 2.5, 3.2, dark, 1.);

    eye(c, 60., y - 1., blink);
    c.fill_ellipse_rot(59., y + 4.5, 2.3, 1.2, 0., [255, 148, 152], 0.85);
}

fn diver(c: &mut Canvas, y: f32, t: f32, blink: bool) {
    let dark = [24, 38, 56];
    let suit = [44, 114, 142];
    let brass = [232, 168, 52];
    let brass_hi = [255, 224, 126];
    let glass = [138, 226, 255];
    let flipper = [255, 134, 42];
    let kick = (t * 6.5).sin();

    // Kicking swim flippers
    for d in [-1., 1.] {
        let dy = d * (4. + kick * 3.5);
        let a = d * 0.18 + kick * 0.25 * d;
        c.fill_capsule(31., y + 3., 22., y + 3. + dy, 3.6, dark, 1.);
        c.fill_capsule(31., y + 3., 22., y + 3. + dy, 2.5, suit, 1.);
        c.fill_ellipse_rot(15., y + 3. + dy * 1.2, 7.5, 3.2, a, dark, 1.);
        c.fill_ellipse_rot(15., y + 3. + dy * 1.2, 6.3, 2.2, a, flipper, 1.);
    }

    // Yellow oxygen tank on back
    c.fill_capsule(33., y - 8., 47., y - 8., 5.2, dark, 1.);
    c.fill_capsule(33., y - 8., 47., y - 8., 4.0, SUN, 1.);
    c.fill_capsule(47., y - 8., 51., y - 6., 1.8, dark, 1.);

    // Wetsuit torso & reaching arm
    c.fill_ellipse_rot(41., y + 2., 13.5, 7.5, -0.08, dark, 1.);
    c.fill_ellipse_rot(41., y + 2., 12.2, 6.3, -0.08, suit, 1.);
    c.fill_capsule(46., y + 6., 58., y + 11. + kick * 1.5, 3.4, dark, 1.);
    c.fill_capsule(46., y + 6., 58., y + 11. + kick * 1.5, 2.3, suit, 1.);
    c.fill_circle(59., y + 11.5 + kick * 1.5, 2.8, flipper, 1.);

    // Vintage brass diving helmet
    let hx = 61.;
    let hy = y - 1.;
    c.fill_circle(hx, hy, 13.8, dark, 1.);
    c.fill_circle(hx, hy, 12.4, brass, 1.);
    c.fill_ellipse_rot(hx - 4., hy - 6.5, 4.8, 2.2, -0.45, brass_hi, 0.85);
    // Collar ring
    c.fill_capsule(50., hy - 8., 50., hy + 8., 2.6, dark, 1.);
    c.fill_capsule(50., hy - 8., 50., hy + 8., 1.6, brass_hi, 1.);

    // Glass porthole & peeking eyes
    c.fill_circle(hx + 3.2, hy, 8.6, dark, 1.);
    c.fill_circle(hx + 3.2, hy, 7.4, glass, 1.);
    eye(c, hx + 4.5, hy - 0.5, blink);
    c.fill_ellipse_rot(hx + 0.5, hy - 4.2, 2.8, 1.3, -0.6, PEARL, 0.85);

    // Rising air bubbles from helmet
    for i in 0..3 {
        let u = (t * 0.75 + i as f32 * 0.33).fract();
        c.stroke_circle(
            54. + 2.5 * (u * 7. + i as f32).sin(),
            y - 12. - 24. * u,
            1.2 + 2.0 * u,
            0.85,
            [153, 231, 255],
        );
    }
}

fn whale(c: &mut Canvas, y: f32, t: f32, blink: bool) {
    let body = [44, 122, 198];
    let hi = [108, 184, 242];
    let shade = [26, 80, 148];
    let belly = [218, 245, 255];
    let pleat = [126, 182, 224];
    let spout = [110, 222, 255];

    let wag = (t * 2.8).sin();
    let ty = y + 2. + wag * 3.2;

    // Graceful arching water spout fountain from blowhole
    let jet = 0.55 + 0.45 * (t * 2.0).sin().abs();
    let bx = 61.;
    let by = y - 16.;
    c.fill_capsule(bx, by, bx, by - 14.5 * jet, 2.0, spout, 0.88);
    c.fill_capsule(bx, by - 2., bx, by - 13.0 * jet, 1.0, PEARL, 0.65);
    for d in [-1., 1.] {
        for i in 1..=8 {
            let u = i as f32 / 8.;
            let sx = bx + d * (13.5 * u * jet + 1.0);
            let sy = by - jet * (11.5 + 16.5 * u - 14.5 * u * u);
            let r = (2.1 - 0.85 * u) * (0.65 + 0.35 * jet);
            c.fill_circle(sx, sy, r, spout, 0.88 * (1. - 0.3 * u));
            c.fill_circle(sx, sy - 0.4, r * 0.52, PEARL, 0.82 * (1. - 0.35 * u));
        }
    }

    // Smooth crescent tail fluke blades (drawn behind peduncle)
    for pass in 0..2 {
        let (pad, col) = if pass == 0 { (1.5, INK) } else { (0., shade) };
        c.fill_ellipse_rot(12.5, ty - 7.0, 9.6 + pad, 3.8 + pad * 0.7, -0.82 + wag * 0.14, col, 1.);
        c.fill_ellipse_rot(13.0, ty + 7.0, 9.6 + pad, 3.8 + pad * 0.7, 0.82 + wag * 0.14, col, 1.);
    }
    c.fill_ellipse_rot(13.2, ty - 6.4, 6.2, 1.8, -0.82 + wag * 0.14, body, 0.9);
    c.fill_ellipse_rot(13.5, ty + 6.4, 6.2, 1.8, 0.82 + wag * 0.14, body, 0.9);

    // Small curved dorsal fin near rear back
    c.fill_triangle((31., y - 5.5), (35., y - 16.0), (43., y - 7.5), INK, 1.);
    c.fill_triangle((32.6, y - 6.0), (35.5, y - 14.0), (41.4, y - 7.6), shade, 1.);

    // Far pectoral fin peeking beneath chest
    c.fill_ellipse_rot(55., y + 14.5, 7.6, 3.3, 0.42 - wag * 0.1, INK, 1.);
    c.fill_ellipse_rot(55., y + 14.5, 6.3, 2.2, 0.42 - wag * 0.1, shade, 1.);

    // Seamless iconic whale silhouette: massive domed head tapering smoothly into tail stock
    for pass in 0..2 {
        let (pad, col) = if pass == 0 { (1.5, INK) } else { (0., body) };
        c.fill_capsule(32., y + 2.5, 22., y + 2.8 + wag * 1.4, 6.8 + pad, col, 1.);
        c.fill_capsule(23., y + 2.8 + wag * 1.4, 15.5, ty, 3.8 + pad, col, 1.);
        c.fill_ellipse_rot(38., y + 1.5, 17.8 + pad, 10.6 + pad, 0.12, col, 1.);
        c.fill_ellipse_rot(54., y - 1.5, 21.5 + pad, 15.8 + pad, -0.05, col, 1.);
        c.fill_ellipse_rot(67.5, y - 1.5, 11.8 + pad, 11.8 + pad, 0.05, col, 1.);
        c.fill_capsule(36., y - 5., 66., y - 11., 5.2 + pad, col, 1.);
        c.fill_capsule(36., y + 7.5, 68., y + 6.8, 6.0 + pad, col, 1.);
    }

    // Sunlit azure back highlight & blowhole dimple
    c.fill_ellipse_rot(54., y - 10.2, 15.5, 4.6, -0.08, hi, 0.72);
    c.fill_ellipse_rot(67.5, y - 8.2, 7.0, 2.8, 0.22, hi, 0.58);
    c.fill_ellipse_rot(bx, by + 0.8, 2.6, 1.0, 0., INK, 0.85);

    // Signature pale pleated lower jaw & ventral belly
    c.fill_ellipse_rot(55.5, y + 7.2, 18.2, 7.2, -0.07, belly, 1.);
    c.fill_ellipse_rot(68.0, y + 5.8, 9.6, 4.8, -0.14, belly, 1.);
    // Ventral throat pleats (longitudinal whale grooves)
    for i in 0..5 {
        let dy = i as f32 * 2.05;
        let x0 = 43. + i as f32 * 2.2;
        let x1 = 74.2 - i as f32 * 1.4;
        let y0 = y + 6.4 + dy * 0.75;
        let y1 = y + 4.8 + dy * 0.78;
        c.fill_capsule(x0, y0, x1, y1, 0.68, pleat, 0.85);
    }

    // Wide gentle curved whale smile along the jaw
    c.fill_capsule(77.5, y + 3.2, 67.5, y + 5.2, 1.0, INK, 1.);
    c.fill_capsule(67.5, y + 5.2, 58.2, y + 4.2, 1.0, INK, 1.);
    c.fill_capsule(58.2, y + 4.2, 56.2, y + 2.6, 0.85, INK, 0.9);

    // Expressive glossy eye & cute rosy cheek positioned cleanly above smile corner
    eye(c, 65.5, y - 1.5, blink);
    c.fill_ellipse_rot(59.8, y + 1.8, 2.6, 1.3, 0., [255, 166, 188], 0.82);

    // Long graceful near pectoral flipper
    let flip = -0.52 + wag * 0.16;
    c.fill_ellipse_rot(48.5, y + 10.2, 10.6, 4.4, flip, INK, 1.);
    c.fill_ellipse_rot(48.5, y + 10.2, 9.3, 3.2, flip, shade, 1.);
    c.fill_ellipse_rot(49.5, y + 9.2, 6.8, 1.6, flip, body, 0.85);

    // Subtle rising bubbles near snout
    for i in 0..2 {
        let u = (t * 0.6 + i as f32 * 0.5).fract();
        c.stroke_circle(
            81. + 1.8 * (u * 6.).sin(),
            y - 2. - 24. * u,
            1.0 + 1.6 * u,
            0.8,
            [153, 231, 255],
        );
    }
}

fn swordfish(c: &mut Canvas, y: f32, t: f32, blink: bool) {
    let back = [28, 84, 168];
    let mid = [62, 168, 226];
    let fin = [22, 62, 126];
    let fin_hi = [92, 194, 242];
    let belly = [226, 244, 255];
    let sword_dark = [36, 68, 114];
    let sword_hi = [222, 244, 255];

    let wave = (t * 6.5).sin();
    let ty = y + wave * 3.5;

    // Tall curved sickle-shaped sail dorsal fin
    c.fill_triangle((32., y - 5.5), (37., y - 28.0), (50., y - 6.0), INK, 1.);
    c.fill_triangle((33.5, y - 6.0), (37.5, y - 25.8), (48.2, y - 6.4), fin, 1.);
    c.fill_capsule(46.8, y - 8.0, 38.2, y - 24.6, 1.25, fin_hi, 0.85);
    // Small second dorsal fin & anal fin near tail
    c.fill_triangle((21., y - 3.5), (18., y - 10.0), (26., y - 3.5), INK, 1.);
    c.fill_triangle((21.6, y - 3.8), (19.2, y - 8.6), (25.2, y - 3.8), fin, 1.);
    c.fill_triangle((22., y + 3.5), (19., y + 10.0), (28., y + 4.0), INK, 1.);
    c.fill_triangle((22.6, y + 3.8), (20.2, y + 8.6), (27.0, y + 4.0), fin, 1.);

    // Deeply forked crescent lunate tail fin
    for d in [-1., 1.] {
        let tip = (5. + wave * 1.5, ty + d * 16.5);
        c.fill_triangle((18., ty), tip, (12., ty + d * 2.5), INK, 1.);
        c.fill_triangle((17., ty), (tip.0 + 1.5, tip.1 - d * 1.8), (12.8, ty + d * 2.2), fin, 1.);
        c.fill_capsule(16., ty + d * 1.0, tip.0 + 2.5, tip.1 - d * 2.5, 0.9, fin_hi, 0.65);
    }

    // Long razor-sharp sword (rostrum) projecting straight ahead
    c.fill_triangle((50., y - 5.2), (86.5, y - 1.8), (50., y + 1.8), INK, 1.);
    c.fill_triangle((51., y - 4.0), (84.0, y - 1.8), (51., y + 0.6), sword_dark, 1.);
    c.fill_capsule(52., y - 1.0, 82.5, y - 1.8, 1.0, sword_hi, 0.94);

    // Sleek hydrodynamic torpedo body & seamless tail peduncle
    for pass in 0..2 {
        let (pad, col) = if pass == 0 { (1.4, INK) } else { (0., back) };
        c.fill_capsule(28., y, 15.5, ty, 3.0 + pad, col, 1.);
        c.fill_ellipse_rot(39., y, 20.5 + pad, 9.2 + pad, 0.02, col, 1.);
        c.fill_ellipse_rot(49.5, y - 0.4, 10.5 + pad, 7.2 + pad, -0.04, col, 1.);
        // Sleek lower jaw tucked cleanly beneath the sword
        c.fill_triangle(
            (50., y + 0.5),
            (63. + pad, y + 1.8),
            (50., y + 5.6 + pad),
            col,
            1.,
        );
    }

    // Electric turquoise lateral stripe & gleaming silver belly
    c.fill_ellipse_rot(40., y + 0.4, 18.0, 4.2, 0.02, mid, 0.9);
    c.fill_ellipse_rot(41., y + 4.8, 17.0, 3.9, -0.02, belly, 1.);
    c.fill_ellipse_rot(52., y + 3.4, 6.2, 2.0, -0.1, belly, 0.95);
    c.fill_ellipse_rot(41., y - 5.6, 12.5, 1.9, -0.04, fin_hi, 0.48);

    // Mouth line & gill slits
    c.fill_capsule(52., y + 2.4, 61.5, y + 1.6, 0.85, INK, 0.95);
    for i in 0..2 {
        let gx = 44. + i as f32 * 2.6;
        c.fill_capsule(gx, y - 3.0, gx - 1.0, y + 2.6, 0.75, fin, 0.95);
    }

    // Long slender swept-back pectoral fin
    let p_wave = wave * 1.4;
    c.fill_triangle((42., y + 4.0), (28., y + 15.0 + p_wave), (46.5, y + 7.0), INK, 1.);
    c.fill_triangle((42.5, y + 4.8), (30.2, y + 13.8 + p_wave), (45.5, y + 6.8), fin, 1.);
    c.fill_capsule(43.5, y + 5.6, 32.5, y + 12.4 + p_wave, 0.8, fin_hi, 0.65);

    // Sharp glossy eye right behind the sword base
    eye(c, 51.5, y - 2.2, blink);

    // Streamline bubbles
    for i in 0..2 {
        let u = (t * 0.72 + i as f32 * 0.5).fract();
        c.stroke_circle(
            70. + 2. * (u * 7.).sin(),
            y - 5. - 24. * u,
            0.9 + 1.5 * u,
            0.8,
            [153, 231, 255],
        );
    }
}

fn hammerhead(c: &mut Canvas, y: f32, t: f32, blink: bool) {
    let body = [88, 126, 156];
    let hi = [132, 168, 198];
    let fin = [54, 86, 114];
    let belly = PEARL;

    let wave = (t * 5.2).sin();
    let ty = y + wave * 3.8;

    // Asymmetric heterocercal shark tail (tall upper lobe, shorter lower lobe)
    let up_tip = (5. + wave * 1.5, ty - 19.5);
    c.fill_triangle((18., ty - 1.), up_tip, (12.5, ty + 1.), INK, 1.);
    c.fill_triangle((17.2, ty - 0.8), (up_tip.0 + 1.8, up_tip.1 + 2.2), (13.4, ty + 0.6), fin, 1.);
    let lo_tip = (10. + wave * 1.4, ty + 12.5);
    c.fill_triangle((18., ty + 1.), lo_tip, (13.5, ty - 0.5), INK, 1.);
    c.fill_triangle((17.2, ty + 0.8), (lo_tip.0 + 1.2, lo_tip.1 - 1.8), (14.2, ty), fin, 1.);

    // Tall swept shark dorsal fin + small second dorsal fin
    c.fill_triangle((33., y - 7.), (36.5, y - 28.5), (51., y - 8.5), INK, 1.);
    c.fill_triangle((34.6, y - 7.4), (37.2, y - 26.2), (49.4, y - 8.6), fin, 1.);
    c.fill_capsule(47.5, y - 9.5, 38.2, y - 24.5, 1.1, hi, 0.55);
    c.fill_triangle((22., y - 4.5), (20., y - 10.5), (27.5, y - 4.5), INK, 1.);
    c.fill_triangle((22.6, y - 4.6), (21.0, y - 9.0), (26.6, y - 4.6), fin, 1.);

    // Far (upper-right) hammer lobe extending behind the head bridge
    c.fill_capsule(66., y - 3., 75.5, y - 14.5, 5.2, INK, 1.);
    c.fill_capsule(66., y - 3., 75.5, y - 14.5, 3.8, fin, 1.);
    c.fill_circle(75.5, y - 14.5, 5.4, INK, 1.);
    c.fill_circle(75.5, y - 14.5, 4.1, body, 1.);

    // Seamless streamlined shark torso, tail peduncle & narrower neck
    for pass in 0..2 {
        let (pad, col) = if pass == 0 { (1.4, INK) } else { (0., body) };
        c.fill_capsule(28., y + 1., 15.8, ty, 3.4 + pad, col, 1.);
        c.fill_ellipse_rot(38., y + 1., 18.0 + pad, 9.4 + pad, 0.06, col, 1.);
        c.fill_ellipse_rot(48.5, y + 0.5, 16.5 + pad, 11.0 + pad, -0.04, col, 1.);
        c.fill_capsule(56., y, 68., y - 1.5, 7.6 + pad, col, 1.);
    }

    // Dorsal sheen & crisp white belly
    c.fill_ellipse_rot(47., y - 6.0, 13.0, 3.2, -0.08, hi, 0.65);
    c.fill_ellipse_rot(48., y + 6.6, 15.8, 4.5, -0.02, belly, 1.);
    c.fill_ellipse_rot(60., y + 5.2, 7.5, 3.0, -0.1, belly, 0.95);

    // 5 shark gill slits
    for i in 0..5 {
        let gx = 46. + i as f32 * 2.1;
        c.fill_capsule(gx, y - 3.2, gx - 0.8, y + 2.6, 0.65, fin, 0.95);
    }

    // Underslung toothy shark grin behind the hammer head
    c.fill_ellipse_rot(60.2, y + 6.6, 5.8, 3.1, -0.12, INK, 1.);
    for i in 0..3 {
        let tx = 55.8 + i as f32 * 2.8;
        c.fill_triangle((tx, y + 4.8), (tx + 2.4, y + 4.5), (tx + 1.2, y + 7.6), PEARL, 1.);
    }

    // Swept shark pectoral fin & pelvic fin
    let p_wave = wave * 1.5;
    c.fill_triangle((43., y + 6.5), (37.5, y + 20. + p_wave), (52.5, y + 8.5), INK, 1.);
    c.fill_triangle((43.8, y + 7.0), (39.0, y + 18.4 + p_wave), (51.4, y + 8.4), fin, 1.);
    c.fill_triangle((29., y + 6.5), (26.5, y + 13.), (34., y + 6.5), INK, 1.);
    c.fill_triangle((29.5, y + 6.8), (27.6, y + 11.6), (33., y + 6.8), fin, 1.);

    // Near (lower-front) cephalofoil hammer bar & bulbous tip (3D foreground)
    c.fill_capsule(71.5, y - 3.5, 71.0, y + 10.2, 5.4, INK, 1.);
    c.fill_circle(71.0, y + 10.2, 5.9, INK, 1.);
    c.fill_capsule(71.5, y - 3.5, 71.0, y + 10.2, 4.1, body, 1.);
    c.fill_circle(71.0, y + 10.2, 4.6, body, 1.);
    // Subtle front bridge highlight along the cephalofoil
    c.fill_capsule(73.2, y - 4.5, 72.8, y + 6.0, 1.6, hi, 0.72);

    // Side profile: keep the blinking eye between the gills and the hammer.
    eye(c, 61., y - 2., blink);

    // Rising bubbles
    for i in 0..2 {
        let u = (t * 0.68 + i as f32 * 0.5).fract();
        c.stroke_circle(
            84. + 0.9 * (u * 7.).sin(),
            y - 4. - 24. * u,
            1.0 + 1.6 * u,
            0.8,
            [153, 231, 255],
        );
    }
}

pub(super) fn draw(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let kind = SPECIES[p.palette_idx % FISH_COUNT];
    let t = p.anim_time + p.palette_idx as f32 * 1.7;
    let wave = (t * 6.).sin();
    let y = 48. + (t * 2.).sin() * 2.;
    let (w, h, body, fin, belly) = match kind {
        Squid | Octopus => return cephalopod(&mut c, kind == Squid, y, t, p.blink),
        Penguin => return penguin(&mut c, y, t, p.blink),
        Starfish => return starfish(&mut c, y, t, p.blink),
        Seahorse => return seahorse(&mut c, y, t, p.blink),
        Jellyfish => return jellyfish(&mut c, y, t, p.blink),
        Crab => return crab(&mut c, y, t, p.blink),
        SeaTurtle => return sea_turtle(&mut c, y, t, p.blink),
        MantaRay => return manta_ray(&mut c, y, t, p.blink),
        Axolotl => return axolotl(&mut c, y, t, p.blink),
        Narwhal => return narwhal(&mut c, y, t, p.blink),
        Nautilus => return nautilus(&mut c, y, t, p.blink),
        Diver => return diver(&mut c, y, t, p.blink),
        Whale => return whale(&mut c, y, t, p.blink),
        Swordfish => return swordfish(&mut c, y, t, p.blink),
        Hammerhead => return hammerhead(&mut c, y, t, p.blink),
        Common => (23., 14., [41, 183, 173], [19, 113, 139], [160, 247, 211]),
        Snakehead => (30., 10., [100, 124, 77], [51, 77, 56], [218, 209, 142]),
        Goldfish => (19., 17., [255, 148, 22], [236, 77, 24], SUN),
        Angler => (22., 19., [103, 75, 158], [57, 42, 111], [184, 136, 202]),
        Shark => (28., 13., [100, 143, 175], [52, 91, 127], PEARL),
        Clown => (22., 14., [255, 108, 31], INK, [255, 175, 65]),
        Puffer => (19., 19., [242, 191, 57], [159, 97, 30], [255, 241, 174]),
        Koi => (27., 12., PEARL, [244, 88, 44], [200, 222, 234]),
        Tang => (22., 16., [34, 108, 243], SUN, [70, 181, 255]),
        Angel => (15., 20., [190, 226, 234], [46, 81, 113], PEARL),
        Betta => (18., 10., [30, 153, 205], [215, 32, 88], [109, 233, 246]),
    };
    let base = 49. - w;
    let tail = 7. + wave * 2.;
    let ty = y + wave * 4.;
    let oval = |c: &mut Canvas, x, y, rx, ry, angle, color| {
        c.fill_ellipse_rot(x, y, rx, ry, angle, color, 1.);
    };
    match kind {
        Betta | Goldfish => {
            for i in -2..=2 {
                let f = i as f32;
                let a = f * 0.38 + wave * 0.16;
                let x = base - 10. * a.cos();
                let v = ty - 12. * a.sin();
                oval(&mut c, x, v, 14., 6., a, fin);
                oval(
                    &mut c,
                    x,
                    v,
                    12.,
                    1.2,
                    a,
                    if kind == Betta { [255, 112, 142] } else { SUN },
                );
            }
        }
        Snakehead => oval(&mut c, 14., ty, 10., 8., 0., fin),
        _ => {
            let size = if kind == Shark { 18. } else { 11. };
            for d in [-1., 1.] {
                c.fill_triangle(
                    (base + 8., y),
                    (tail, ty + d * size),
                    (tail + 4., ty - d * 2.),
                    fin,
                    1.,
                );
            }
        }
    }
    match kind {
        Shark => c.fill_triangle((33., y - 8.), (37., y - 29.), (55., y - 9.), fin, 1.),
        Angel | Betta => {
            for d in [-1., 1.] {
                let tip = if kind == Angel { 35. } else { 24. };
                c.fill_triangle((32. + wave * 2., y + d * tip), (57., y), (36., y), fin, 1.);
                c.fill_capsule(40., y + d * 9., 31. + wave * 3., y + d * tip, 1., body, 1.);
            }
        }
        Puffer => {
            for i in 0..17 {
                let a = i as f32 * std::f32::consts::TAU / 17.;
                let point = |r: f32, a: f32| (49. + r * a.cos(), y + r * a.sin());
                c.fill_triangle(
                    point(18., a - 0.14),
                    point(25. + wave, a),
                    point(18., a + 0.14),
                    fin,
                    1.,
                );
            }
        }
        Angler => (),
        _ => oval(&mut c, 41., y - h + 2., w * 0.64, 5., -0.13, fin),
    }
    oval(&mut c, 49., y, w + 1.4, h + 1.4, 0., INK);
    oval(&mut c, 49., y, w, h, 0., body);
    oval(&mut c, 50., y + h * 0.57, w * 0.78, h * 0.39, 0., belly);
    let mouth = 47. + w;
    match kind {
        Clown | Angel => {
            for x in [37., 49., 60.] {
                let height = h * if x == 49. { 1. } else { 0.77 };
                oval(&mut c, x, y, 4.6, height, 0.12, INK);
                if kind == Clown {
                    oval(&mut c, x, y, 3., height, 0.12, PEARL);
                }
            }
        }
        Tang => {
            oval(&mut c, 45., y - 4., 17., 7., -0.18, INK);
            oval(&mut c, 46., y - 3., 8., 3., -0.18, body);
        }
        Koi => {
            for (x, dy, r, k) in [
                (34., -3., 6., fin),
                (47., 1., 5., INK),
                (58., -5., 6., fin),
                (63., 4., 3., fin),
            ] {
                oval(&mut c, x, y + dy, r, r, 0., k);
            }
        }
        Common | Snakehead | Puffer => {
            for i in 0..5 {
                let x = 49. + (i as f32 - 2.5) * w * 0.29;
                oval(
                    &mut c,
                    x,
                    y - 4. + (i % 2) as f32 * 3.,
                    2.,
                    if kind == Snakehead { 4. } else { 2. },
                    0.5,
                    fin,
                );
            }
        }
        Angler => {
            let bulb = 73. + wave * 3.;
            for i in 0..24 {
                let u = i as f32 / 23.;
                oval(
                    &mut c,
                    49. + (bulb - 49.) * u,
                    y - 17. - 12. * (u * 3.14).sin() - 4. * u,
                    1.45,
                    1.45,
                    0.,
                    INK,
                );
            }
            c.fill_ellipse_rot(bulb, y - 21., 9. + wave, 9. + wave, 0., SUN, 0.28);
            oval(&mut c, bulb, y - 21., 5., 5., 0., SUN);
            oval(&mut c, bulb - 1., y - 22., 2.5, 2.5, 0., PEARL);
        }
        Shark => {
            for i in 0..3 {
                let x = 48. + i as f32 * 3.;
                c.fill_capsule(x, y - 5., x - 1., y + 1., 0.8, fin, 1.);
            }
        }
        _ => (),
    }
    oval(&mut c, 41., y + 5., 8., 3.6, -0.55 + wave * 0.24, fin);
    let eye = 49. + w * 0.61;
    let size = if kind == Angler { 6. } else { 3.7 };
    if p.blink {
        c.fill_capsule(eye - 3., y - 3., eye + 3., y - 3., 1., INK, 1.);
    } else {
        oval(&mut c, eye, y - 3., size + 1., size + 1., 0., PEARL);
        oval(&mut c, eye + 0.6, y - 3., size, size, 0., INK);
        oval(&mut c, eye + 1., y - 4.5, 1.2, 1.2, 0., PEARL);
    }
    if matches!(kind, Shark | Angler) {
        oval(&mut c, mouth - 7., y + 5., 8., 4.3, 0., INK);
        for i in 0..4 {
            let x = mouth - 13. + i as f32 * 3.4;
            c.fill_triangle(
                (x, y + 2.5),
                (x + 3., y + 2.5),
                (x + 1.5, y + 6.),
                PEARL,
                1.,
            );
        }
    } else {
        c.fill_capsule(mouth - 6., y + 4., mouth - 1., y + 2., 1., INK, 1.);
    }
    for i in 0..2 {
        let u = (t * 0.66 + i as f32 * 0.5).fract();
        c.stroke_circle(
            mouth + 5. + 2. * (u * 7.).sin(),
            y - 35. * u,
            1. + 2. * u,
            0.8,
            [153, 231, 255],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{BirdPose, PetKind};

    #[test]
    fn all_ocean_species_render_visible_pixels_with_valid_clearance() {
        let mut buf = vec![0u8; (CANVAS_SIZE * CANVAS_SIZE * 4) as usize];
        for idx in 0..FISH_COUNT {
            for &blink in &[false, true] {
                let p = RenderParams {
                    tree_climb: None,
                    primate_variant: 0,
                    tricycle: false,
                    roll_angle: 0.0,
                    pet_kind: PetKind::Fish,
                    pose: BirdPose::Flying,
                    facing_right: !blink,
                    anim_time: 1.25,
                    forest_stroke: None,
                    flap_phase: 0.0,
                    action_time: 0.0,
                    walk_phase: 0.0,
                    blink,
                    chirp_timer: 0.0,
                    heart_timer: 0.0,
                    hop_offset_y: 0.0,
                    tilt_rad: 0.0,
                    silk_anchor: None,
                    ledge_throw_time: None,
                    palette_idx: idx,
                    swimming_in_sea: false,
                };
                draw(&mut buf, &p);
                let visible = buf.chunks_exact(4).filter(|px| px[3] > 20).count();
                assert!(visible > 200, "ocean species {idx} rendered too few pixels: {visible}");
            }
            for &dorsal in &[false, true] {
                let c = fish_clearance(idx, dorsal);
                assert!((15..=42).contains(&c), "unexpected clearance {c} for species {idx}");
            }
        }
    }
}
