use super::{BirdPose, Canvas, RenderParams, CANVAS_SIZE, FOOT_Y};

const INK: [u8; 3] = [44, 34, 32];

fn hoof_leg(c: &mut Canvas<'_>, top: (f32, f32), bot: (f32, f32), r: f32, coat: [u8; 3], hoof: [u8; 3]) {
    c.fill_capsule(top.0, top.1, bot.0, bot.1, r + 1.1, INK, 1.0);
    c.fill_capsule(top.0, top.1, bot.0, bot.1, r, coat, 1.0);
    c.fill_ellipse_rot(bot.0 + 0.4, bot.1 + 0.5, r + 0.9, 1.6, 0.0, INK, 1.0);
    c.fill_ellipse_rot(bot.0 + 0.4, bot.1 + 0.5, r + 0.1, 0.95, 0.0, hoof, 1.0);
}

fn draw_eye(c: &mut Canvas<'_>, x: f32, y: f32, r: f32, blink: bool) {
    if blink {
        c.fill_capsule(x - r, y, x + r, y, 0.65, INK, 1.0);
    } else {
        c.fill_circle(x, y, r, INK, 1.0);
        c.fill_circle(x + r * 0.3, y - r * 0.32, (r * 0.34).max(0.5), [255, 255, 255], 1.0);
    }
}

pub fn draw_pig(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let pink = [248, 178, 188];
    let shade = [222, 138, 154];
    let snout = [252, 152, 168];
    let hoof = [92, 62, 68];
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking { p.walk_phase.sin() } else { 0.0 };
    let bob = if walking { -p.walk_phase.sin().abs() * 1.8 } else { (p.anim_time * 2.4).sin() * 0.5 };

    if !dragged {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.5, 17.0, 2.6, 0.0, [20, 24, 30], 0.28);
    }
    let cx = 42.0;
    let by = if sleeping { FOOT_Y - 10.5 } else { FOOT_Y - 17.0 + bob };

    // Curly spring tail on the left
    let wag = (p.anim_time * 7.0).sin() * 1.8;
    let t0 = (cx - 15.5, by - 1.5);
    let t1 = (cx - 21.0, by - 4.0 + wag);
    let t2 = (cx - 19.5, by + 0.5 + wag);
    for (r, col) in [(2.1, INK), (1.15, shade)] {
        c.fill_capsule(t0.0, t0.1, t1.0, t1.1, r, col, 1.0);
        c.fill_capsule(t1.0, t1.1, t2.0, t2.1, r, col, 1.0);
    }

    // Back legs
    if !sleeping {
        for &(dx, s) in &[(-9.5, -step), (7.5, step)] {
            let lift = s.max(0.0) * 2.6;
            hoof_leg(&mut c, (cx + dx, by + 6.0), (cx + dx + s * 4.5, FOOT_Y - 1.5 - lift), 2.3, shade, hoof);
        }
    }

    // Plump round pig body
    c.fill_ellipse_rot(cx, by, 17.5, 12.2, 0.0, INK, 1.0);
    c.fill_ellipse_rot(cx, by, 16.1, 10.9, 0.0, shade, 1.0);
    c.fill_ellipse_rot(cx - 0.5, by - 1.4, 15.0, 9.4, 0.0, pink, 1.0);

    // Front legs
    if !sleeping {
        for &(dx, s) in &[(-7.0, step), (10.0, -step)] {
            let lift = s.max(0.0) * 2.6;
            hoof_leg(&mut c, (cx + dx, by + 6.5), (cx + dx + s * 4.5, FOOT_Y - 1.5 - lift), 2.4, pink, hoof);
        }
    }

    // Round head + floppy pig ears + oval snout
    let hx = cx + 14.5;
    let hy = by - if sleeping { 2.0 } else { 4.2 };
    // Back ear
    c.fill_ellipse_rot(hx - 1.0, hy - 9.2, 4.4, 3.0, -0.35, INK, 1.0);
    c.fill_ellipse_rot(hx - 1.0, hy - 9.2, 3.2, 2.0, -0.35, shade, 1.0);
    c.fill_circle(hx, hy, 10.2, INK, 1.0);
    c.fill_circle(hx, hy, 8.9, pink, 1.0);
    // Front ear flopping slightly forward
    c.fill_ellipse_rot(hx - 4.8, hy - 7.8, 4.8, 3.2, 0.45, INK, 1.0);
    c.fill_ellipse_rot(hx - 4.8, hy - 7.8, 3.6, 2.1, 0.45, shade, 1.0);
    // Snout
    c.fill_ellipse_rot(hx + 8.2, hy + 1.8, 4.8, 3.8, 0.0, INK, 1.0);
    c.fill_ellipse_rot(hx + 8.2, hy + 1.8, 3.6, 2.7, 0.0, snout, 1.0);
    c.fill_circle(hx + 7.2, hy + 1.7, 0.9, INK, 0.9);
    c.fill_circle(hx + 9.5, hy + 1.7, 0.9, INK, 0.9);
    draw_eye(&mut c, hx + 3.2, hy - 2.0, 1.8, p.blink || sleeping);
}

pub fn draw_cow(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let white = [248, 246, 240];
    let shade = [212, 208, 200];
    let spot = [48, 44, 52];
    let muzzle = [244, 186, 190];
    let horn = [226, 206, 162];
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking { p.walk_phase.sin() } else { 0.0 };
    let bob = if walking { -p.walk_phase.sin().abs() * 1.8 } else { (p.anim_time * 2.1).sin() * 0.5 };

    if !dragged {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.5, 22.5, 3.0, 0.0, [20, 24, 30], 0.28);
    }
    let cx = 39.0;
    let by = if sleeping { FOOT_Y - 13.5 } else { FOOT_Y - 26.5 + bob };

    // Long tail with black tuft
    let sway = (p.anim_time * 3.8).sin() * 3.0;
    c.fill_capsule(cx - 19.5, by - 2.5, cx - 25.5 + sway, by + 13.5, 2.0, INK, 1.0);
    c.fill_capsule(cx - 19.5, by - 2.5, cx - 25.5 + sway, by + 13.5, 1.1, white, 1.0);
    c.fill_circle(cx - 25.8 + sway, by + 14.5, 3.1, spot, 1.0);

    // Back legs
    if !sleeping {
        for &(dx, s) in &[(-12.5, -step), (11.0, step)] {
            let lift = s.max(0.0) * 3.2;
            hoof_leg(&mut c, (cx + dx, by + 7.0), (cx + dx + s * 6.0, FOOT_Y - 1.6 - lift), 2.8, shade, spot);
        }
    }

    // Large cow body + dairy spots
    c.fill_ellipse_rot(cx, by, 22.0, 14.2, 0.0, INK, 1.0);
    c.fill_ellipse_rot(cx, by, 20.5, 12.8, 0.0, shade, 1.0);
    c.fill_ellipse_rot(cx - 0.4, by - 1.5, 19.2, 11.4, 0.0, white, 1.0);
    c.fill_ellipse_rot(cx - 8.0, by - 3.2, 6.6, 5.0, -0.3, spot, 0.95);
    c.fill_ellipse_rot(cx + 5.5, by + 2.2, 5.6, 4.4, 0.25, spot, 0.95);
    c.fill_ellipse_rot(cx + 1.8, by - 6.4, 4.6, 3.0, 0.1, spot, 0.95);

    // Front legs
    if !sleeping {
        for &(dx, s) in &[(-9.5, step), (13.8, -step)] {
            let lift = s.max(0.0) * 3.2;
            hoof_leg(&mut c, (cx + dx, by + 7.5), (cx + dx + s * 6.0, FOOT_Y - 1.6 - lift), 2.9, white, spot);
        }
    }

    // Golden cowbell on neck
    c.fill_capsule(cx + 14.0, by - 6.0, cx + 18.2, by + 4.0, 1.8, [196, 56, 52], 1.0);
    c.fill_circle(cx + 18.5, by + 5.8, 3.2, INK, 1.0);
    c.fill_circle(cx + 18.5, by + 5.8, 2.2, [248, 204, 64], 1.0);

    // Head + horns + ears + big gentle pink muzzle
    let hx = cx + 21.5;
    let hy = by - if sleeping { 4.2 } else { 9.2 };
    for &(dx, lean) in &[(-4.8, -3.0), (2.2, 1.8)] {
        c.fill_capsule(hx + dx, hy - 7.8, hx + dx + lean, hy - 14.5, 2.3, INK, 1.0);
        c.fill_capsule(hx + dx, hy - 7.8, hx + dx + lean, hy - 14.5, 1.35, horn, 1.0);
    }
    c.fill_ellipse_rot(hx - 8.5, hy - 4.2, 5.4, 2.8, -0.25, INK, 1.0);
    c.fill_ellipse_rot(hx - 8.5, hy - 4.2, 4.0, 1.8, -0.25, white, 1.0);
    c.fill_ellipse_rot(hx, hy, 11.4, 10.2, 0.08, INK, 1.0);
    c.fill_ellipse_rot(hx, hy, 10.0, 8.8, 0.08, white, 1.0);
    c.fill_ellipse_rot(hx - 3.6, hy - 3.0, 5.0, 4.0, -0.2, spot, 0.92);
    c.fill_ellipse_rot(hx + 8.0, hy + 3.8, 7.0, 5.2, 0.1, INK, 1.0);
    c.fill_ellipse_rot(hx + 8.0, hy + 3.8, 5.7, 4.0, 0.1, muzzle, 1.0);
    c.fill_circle(hx + 6.6, hy + 3.4, 1.1, INK, 0.85);
    c.fill_circle(hx + 10.0, hy + 3.4, 1.1, INK, 0.85);
    draw_eye(&mut c, hx + 3.0, hy - 2.2, 2.1, p.blink || sleeping);
}

pub fn draw_buffalo(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let coat = [78, 80, 92];
    let shade = [54, 56, 66];
    let hi = [108, 112, 126];
    let horn = [58, 56, 62];
    let horn_hi = [118, 116, 124];
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking { p.walk_phase.sin() } else { 0.0 };
    let bob = if walking { -p.walk_phase.sin().abs() * 1.6 } else { (p.anim_time * 2.0).sin() * 0.4 };

    if !dragged {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.5, 24.0, 3.0, 0.0, [18, 20, 26], 0.30);
    }
    let cx = 38.0;
    let by = if sleeping { FOOT_Y - 14.5 } else { FOOT_Y - 27.5 + bob };

    // Tail
    let sway = (p.anim_time * 3.5).sin() * 2.8;
    c.fill_capsule(cx - 20.0, by - 2.0, cx - 26.0 + sway, by + 13.5, 2.1, INK, 1.0);
    c.fill_capsule(cx - 20.0, by - 2.0, cx - 26.0 + sway, by + 13.5, 1.2, shade, 1.0);
    c.fill_circle(cx - 26.0 + sway, by + 14.2, 2.9, INK, 1.0);

    // Back legs (sturdy)
    if !sleeping {
        for &(dx, s) in &[(-13.5, -step), (11.5, step)] {
            let lift = s.max(0.0) * 3.0;
            hoof_leg(&mut c, (cx + dx, by + 7.0), (cx + dx + s * 5.8, FOOT_Y - 1.6 - lift), 3.1, shade, INK);
        }
    }

    // Broad muscular water-buffalo body with shoulder hump
    c.fill_ellipse_rot(cx + 4.0, by - 4.5, 13.5, 11.5, -0.1, INK, 1.0);
    c.fill_ellipse_rot(cx, by, 23.2, 15.0, 0.0, INK, 1.0);
    c.fill_ellipse_rot(cx, by, 21.6, 13.6, 0.0, shade, 1.0);
    c.fill_ellipse_rot(cx + 0.6, by - 1.8, 20.2, 11.8, 0.0, coat, 1.0);
    c.fill_ellipse_rot(cx + 5.0, by - 6.4, 9.0, 4.4, -0.15, hi, 0.55);

    // Front legs
    if !sleeping {
        for &(dx, s) in &[(-9.8, step), (14.5, -step)] {
            let lift = s.max(0.0) * 3.0;
            hoof_leg(&mut c, (cx + dx, by + 7.5), (cx + dx + s * 5.8, FOOT_Y - 1.6 - lift), 3.2, coat, INK);
        }
    }

    // Head + iconic long sweeping crescent buffalo horns!
    let hx = cx + 22.0;
    let hy = by - if sleeping { 3.5 } else { 8.0 };
    let h_mid1 = (hx - 6.8, hy - 13.5);
    let h_tip1 = (hx - 15.2, hy - 18.8);
    let h_mid2 = (hx + 3.0, hy - 14.0);
    let h_tip2 = (hx - 4.2, hy - 21.2);
    for (m, t) in [(h_mid1, h_tip1), (h_mid2, h_tip2)] {
        c.fill_capsule(hx - 1.2, hy - 7.2, m.0, m.1, 3.1, INK, 1.0);
        c.fill_capsule(m.0, m.1, t.0, t.1, 2.4, INK, 1.0);
        c.fill_capsule(hx - 1.2, hy - 7.2, m.0, m.1, 1.9, horn, 1.0);
        c.fill_capsule(m.0, m.1, t.0, t.1, 1.35, horn_hi, 0.9);
    }
    c.fill_ellipse_rot(hx - 7.8, hy - 3.0, 5.4, 2.6, -0.18, INK, 1.0);
    c.fill_ellipse_rot(hx - 7.8, hy - 3.0, 4.0, 1.6, -0.18, shade, 1.0);
    c.fill_ellipse_rot(hx, hy, 11.8, 10.6, 0.12, INK, 1.0);
    c.fill_ellipse_rot(hx, hy, 10.4, 9.2, 0.12, coat, 1.0);
    c.fill_ellipse_rot(hx + 8.6, hy + 4.0, 6.8, 5.2, 0.12, INK, 1.0);
    c.fill_ellipse_rot(hx + 8.6, hy + 4.0, 5.5, 4.0, 0.12, shade, 1.0);
    c.fill_circle(hx + 7.4, hy + 3.5, 1.1, INK, 0.95);
    c.fill_circle(hx + 10.8, hy + 3.5, 1.1, INK, 0.95);
    draw_eye(&mut c, hx + 3.0, hy - 2.0, 2.0, p.blink || sleeping);
}

pub fn draw_sheep(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    // White sheep (even palette) & Black sheep (odd palette)!
    let black = p.palette_idx % 2 == 1;
    let (wool, wool_shade, wool_hi, face, face_hi) = if black {
        ([58, 56, 66], [38, 36, 46], [86, 84, 98], [76, 74, 86], [108, 106, 120])
    } else {
        ([248, 244, 234], [212, 206, 194], [255, 254, 250], [64, 58, 66], [96, 88, 98])
    };
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking { p.walk_phase.sin() } else { 0.0 };
    let bob = if walking { -p.walk_phase.sin().abs() * 2.2 } else { (p.anim_time * 2.5).sin() * 0.5 };

    if !dragged {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.5, 16.5, 2.5, 0.0, [20, 24, 30], 0.28);
    }
    let cx = 42.0;
    let by = if sleeping { FOOT_Y - 11.0 } else { FOOT_Y - 19.0 + bob };

    // Back slender legs
    if !sleeping {
        for &(dx, s) in &[(-8.5, -step), (7.5, step)] {
            let lift = s.max(0.0) * 3.0;
            hoof_leg(&mut c, (cx + dx, by + 6.5), (cx + dx + s * 4.8, FOOT_Y - 1.5 - lift), 2.0, face, INK);
        }
    }

    // Fluffy cloud-like wool body (layered round puffs!)
    let puffs = [
        (-11.5, 0.5, 7.6), (-5.5, -5.8, 8.2), (3.5, -6.2, 8.4),
        (11.0, -1.0, 7.6), (6.5, 4.8, 7.4), (-4.0, 4.8, 7.6), (0.0, 0.0, 9.6),
    ];
    for &(dx, dy, r) in &puffs {
        c.fill_circle(cx + dx, by + dy, r + 1.25, INK, 1.0);
    }
    for &(dx, dy, r) in &puffs {
        c.fill_circle(cx + dx, by + dy, r, wool_shade, 1.0);
    }
    for &(dx, dy, r) in &puffs {
        c.fill_circle(cx + dx - 0.5, by + dy - 1.1, r * 0.86, wool, 1.0);
    }
    c.fill_circle(cx - 3.5, by - 7.5, 4.2, wool_hi, 0.72);
    c.fill_circle(cx + 4.5, by - 7.2, 3.8, wool_hi, 0.72);

    // Cute fluffy little wool tail on the left
    c.fill_circle(cx - 17.5, by + 1.0, 4.2, INK, 1.0);
    c.fill_circle(cx - 17.5, by + 1.0, 3.0, wool, 1.0);

    // Front slender legs
    if !sleeping {
        for &(dx, s) in &[(-6.0, step), (9.8, -step)] {
            let lift = s.max(0.0) * 3.0;
            hoof_leg(&mut c, (cx + dx, by + 7.0), (cx + dx + s * 4.8, FOOT_Y - 1.5 - lift), 2.1, face_hi, INK);
        }
    }

    // Sweet sheep head + floppy ears + fluffy wool tuft on crown!
    let hx = cx + 16.0;
    let hy = by - if sleeping { 2.0 } else { 4.8 };
    // Droopy sheep ear
    c.fill_ellipse_rot(hx - 6.8, hy - 0.5, 4.8, 2.4, -0.45, INK, 1.0);
    c.fill_ellipse_rot(hx - 6.8, hy - 0.5, 3.6, 1.5, -0.45, face_hi, 1.0);
    // Face
    c.fill_ellipse_rot(hx + 1.0, hy + 1.0, 8.8, 7.6, 0.14, INK, 1.0);
    c.fill_ellipse_rot(hx + 1.0, hy + 1.0, 7.6, 6.4, 0.14, face, 1.0);
    c.fill_ellipse_rot(hx + 3.2, hy + 2.2, 4.4, 3.2, 0.14, face_hi, 0.55);
    // Woolly crown puff on top of head
    for &(dx, dy, r) in &[(-2.5, -5.8, 4.2), (1.8, -6.2, 3.8), (-5.0, -4.0, 3.2)] {
        c.fill_circle(hx + dx, hy + dy, r + 1.0, INK, 1.0);
    }
    for &(dx, dy, r) in &[(-2.5, -5.8, 4.2), (1.8, -6.2, 3.8), (-5.0, -4.0, 3.2)] {
        c.fill_circle(hx + dx, hy + dy, r, wool, 1.0);
    }
    // Bright eyes (with light sclera dot so both white & black sheep look adorable!)
    let ex = hx + 3.6;
    let ey = hy - 0.5;
    if p.blink || sleeping {
        c.fill_capsule(ex - 1.5, ey, ex + 1.5, ey, 0.65, [220, 220, 226], 0.9);
    } else {
        c.fill_circle(ex, ey, 1.9, [245, 245, 250], 0.95);
        c.fill_circle(ex + 0.4, ey, 1.15, INK, 1.0);
        c.fill_circle(ex + 0.6, ey - 0.5, 0.45, [255, 255, 255], 1.0);
    }
}
