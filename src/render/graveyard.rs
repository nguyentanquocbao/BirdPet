use super::{BirdPose, Canvas, RenderParams, CANVAS_SIZE, FOOT_Y};

const INK: [u8; 3] = [30, 28, 38];

fn limb(c: &mut Canvas<'_>, a: (f32, f32), b: (f32, f32), r: f32, col: [u8; 3], shade: [u8; 3]) {
    c.fill_capsule(a.0, a.1, b.0, b.1, r + 1.15, INK, 1.0);
    c.fill_capsule(a.0, a.1, b.0, b.1, r, shade, 1.0);
    c.fill_capsule(a.0 - 0.35, a.1 - 0.35, b.0 - 0.35, b.1 - 0.35, r * 0.68, col, 1.0);
}

fn bandage_stripes(c: &mut Canvas<'_>, a: (f32, f32), b: (f32, f32), r: f32, count: usize, seam: [u8; 3]) {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len = (dx * dx + dy * dy).sqrt().max(0.001);
    let nx = -dy / len;
    let ny = dx / len;
    for i in 1..=count {
        let t = i as f32 / (count + 1) as f32;
        let px = a.0 + dx * t;
        let py = a.1 + dy * t;
        c.fill_capsule(
            px - nx * (r * 0.85),
            py - ny * (r * 0.85),
            px + nx * (r * 0.85),
            py + ny * (r * 0.85),
            0.48,
            seam,
            0.82,
        );
    }
}

/// Xác ướp (Mummy) — bandage-wrapped shambling crypt monster with glowing eyes and fluttering linen strip.
pub fn draw_mummy(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (wrap, shade, seam, eye_col) = match variant {
        1 => ([226, 224, 212], [182, 178, 162], [116, 110, 96], [122, 238, 255]), // Crypt pale + cyan eyes
        2 => ([218, 220, 194], [172, 176, 146], [104, 112, 84], [166, 248, 118]), // Mossy tomb + green eyes
        _ => ([238, 226, 194], [196, 180, 144], [124, 108, 78], [255, 214, 72]),  // Classic linen + amber eyes
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let climbing = p.pose == BirdPose::Climbing;
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking || climbing { p.walk_phase.sin() } else { 0.0 };

    if !dragged && !climbing {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, if sleeping { 17.5 } else { 11.5 }, 2.7, 0.0, [20, 20, 28], 0.30);
    }

    if sleeping {
        // Sarcophagus rest: lying horizontally with arms crossed over chest
        let gy = FOOT_Y - 5.2;
        c.fill_capsule(26.0, gy, 52.0, gy - 0.8, 6.2, INK, 1.0);
        c.fill_capsule(26.0, gy, 52.0, gy - 0.8, 5.0, shade, 1.0);
        c.fill_capsule(26.0, gy - 1.0, 52.0, gy - 1.6, 3.6, wrap, 1.0);
        bandage_stripes(&mut c, (26.0, gy), (52.0, gy - 0.8), 4.6, 6, seam);
        // Crossed arms
        limb(&mut c, (39.0, gy - 4.2), (46.0, gy + 1.2), 1.9, wrap, shade);
        limb(&mut c, (46.0, gy - 4.2), (39.0, gy + 1.2), 1.9, wrap, shade);
        // Wrapped head
        c.fill_ellipse_rot(57.5, gy - 2.2, 8.8, 7.6, 0.15, INK, 1.0);
        c.fill_ellipse_rot(57.5, gy - 2.2, 7.6, 6.4, 0.15, wrap, 1.0);
        c.fill_capsule(52.0, gy - 3.6, 63.0, gy - 1.4, 1.4, [34, 30, 38], 0.92);
        c.fill_capsule(55.0, gy - 2.4, 59.0, gy - 2.0, 0.65, eye_col, 0.55);
        return;
    }

    let bob = if climbing {
        (p.walk_phase * 2.0).sin() * 1.4
    } else if walking {
        -p.walk_phase.sin().abs() * 2.1
    } else if dragged {
        (p.anim_time * 13.0).sin() * 1.5
    } else {
        (p.anim_time * 2.1).sin() * 0.65
    };

    let cx = 44.0;
    let hip_y = FOOT_Y - 19.0 + bob;
    let lean = if walking { 2.6 } else { 1.0 };
    let sh_x = cx + lean;
    let sh_y = hip_y - 16.5;

    // Fluttering loose bandage tail behind head/back
    let wave1 = (p.anim_time * 4.5 + p.walk_phase).sin() * 3.0;
    let wave2 = (p.anim_time * 4.5 + p.walk_phase - 1.2).sin() * 4.2;
    let rib0 = (sh_x - 5.5, sh_y - 5.0);
    let rib1 = (sh_x - 13.5, sh_y - 2.0 + wave1);
    let rib2 = (sh_x - 20.5, sh_y + 2.5 + wave2);
    c.fill_capsule(rib0.0, rib0.1, rib1.0, rib1.1, 2.3, INK, 0.95);
    c.fill_capsule(rib1.0, rib1.1, rib2.0, rib2.1, 1.9, INK, 0.95);
    c.fill_capsule(rib0.0, rib0.1, rib1.0, rib1.1, 1.45, wrap, 1.0);
    c.fill_capsule(rib1.0, rib1.1, rib2.0, rib2.1, 1.15, shade, 1.0);

    // Back leg
    let (bk, bf) = if dragged {
        let kick = (p.anim_time * 15.0).sin() * 4.5;
        ((cx - 3.0, hip_y + 8.5), (cx - 4.0 + kick, hip_y + 17.5))
    } else if climbing {
        let reach = -step * 5.2;
        ((cx + 3.0, hip_y + 6.0 + reach * 0.5), (cx + 10.5, hip_y + 13.0 + reach))
    } else {
        let s = -step;
        let lift = (-step).max(0.0) * 2.5;
        ((cx - 2.2 + s * 4.0, hip_y + 9.2 - lift * 0.4), (cx - 2.6 + s * 6.8, FOOT_Y - 1.8 - lift))
    };
    limb(&mut c, (cx - 2.0, hip_y + 1.0), bk, 2.7, shade, shade);
    limb(&mut c, bk, bf, 2.5, shade, shade);
    bandage_stripes(&mut c, (cx - 2.0, hip_y + 1.0), bf, 2.4, 3, seam);

    // Back arm (shambling forward!)
    let (be, bh) = if climbing {
        let reach = step * 6.8;
        ((sh_x + 4.5, sh_y - 3.5 + reach * 0.5), (sh_x + 12.0, sh_y - 10.5 + reach))
    } else if dragged {
        ((sh_x - 6.0, sh_y - 5.0), (sh_x - 10.0, sh_y - 11.5))
    } else {
        let sway = step * 2.2 + (p.anim_time * 3.0).sin() * 1.1;
        ((sh_x + 7.5, sh_y + 1.5 + sway * 0.5), (sh_x + 15.5, sh_y + 0.5 + sway))
    };
    limb(&mut c, (sh_x + 1.0, sh_y + 1.0), be, 2.4, shade, shade);
    limb(&mut c, be, bh, 2.1, shade, shade);
    bandage_stripes(&mut c, (sh_x + 1.0, sh_y + 1.0), bh, 2.0, 3, seam);

    // Wrapped Torso
    c.fill_capsule(cx, hip_y, sh_x, sh_y, 7.6, INK, 1.0);
    c.fill_capsule(cx, hip_y, sh_x, sh_y, 6.4, shade, 1.0);
    c.fill_capsule(cx - 0.6, hip_y - 0.4, sh_x - 0.6, sh_y - 0.4, 5.1, wrap, 1.0);
    bandage_stripes(&mut c, (cx, hip_y + 2.0), (sh_x, sh_y - 1.0), 6.0, 4, seam);

    // Optional Pharaoh gold collar on variant 0
    if variant == 0 {
        c.fill_ellipse_rot(sh_x + 0.5, sh_y - 0.8, 6.8, 2.5, 0.08, INK, 1.0);
        c.fill_ellipse_rot(sh_x + 0.5, sh_y - 0.8, 5.8, 1.7, 0.08, [232, 186, 54], 1.0);
        c.fill_circle(sh_x + 2.0, sh_y - 0.5, 1.1, [54, 168, 212], 1.0);
    }

    // Front leg
    let (fk, ff) = if dragged {
        let kick = -(p.anim_time * 15.0).sin() * 4.5;
        ((cx + 3.0, hip_y + 8.5), (cx + 4.0 + kick, hip_y + 17.5))
    } else if climbing {
        let reach = step * 5.2;
        ((cx + 5.0, hip_y + 6.0 + reach * 0.5), (cx + 12.5, hip_y + 13.0 + reach))
    } else {
        let s = step;
        let lift = step.max(0.0) * 2.5;
        ((cx + 2.2 + s * 4.0, hip_y + 9.2 - lift * 0.4), (cx + 2.6 + s * 6.8, FOOT_Y - 1.8 - lift))
    };
    limb(&mut c, (cx + 2.0, hip_y + 1.0), fk, 2.8, wrap, shade);
    limb(&mut c, fk, ff, 2.55, wrap, shade);
    bandage_stripes(&mut c, (cx + 2.0, hip_y + 1.0), ff, 2.5, 3, seam);
    c.fill_capsule(ff.0 - 1.0, ff.1, ff.0 + 4.5, ff.1 + 0.5, 2.1, INK, 1.0);
    c.fill_capsule(ff.0 - 0.8, ff.1, ff.0 + 4.2, ff.1 + 0.5, 1.4, wrap, 1.0);

    // Wrapped Head
    let hx = sh_x + 1.5;
    let hy = sh_y - 11.2;
    let tilt = if walking { 0.1 + step * 0.05 } else { 0.05 };
    c.fill_ellipse_rot(hx, hy, 10.2, 9.6, tilt, INK, 1.0);
    c.fill_ellipse_rot(hx, hy, 9.0, 8.4, tilt, shade, 1.0);
    c.fill_ellipse_rot(hx - 0.6, hy - 0.6, 7.8, 7.2, tilt, wrap, 1.0);
    // Criss-cross head bandage seams
    c.fill_capsule(hx - 7.8, hy - 4.2, hx + 7.2, hy - 2.6, 0.52, seam, 0.85);
    c.fill_capsule(hx - 7.5, hy + 4.0, hx + 7.5, hy + 2.6, 0.52, seam, 0.85);
    c.fill_capsule(hx - 5.0, hy - 7.2, hx + 6.2, hy - 4.8, 0.48, seam, 0.78);

    // Dark recessed eye slit + glowing eyes
    c.fill_ellipse_rot(hx + 3.0, hy - 0.2, 5.4, 2.5, tilt, [26, 22, 30], 0.96);
    if !p.blink {
        let pulse = 0.75 + 0.25 * (p.anim_time * 4.0).sin();
        c.fill_circle(hx + 1.2, hy - 0.2, 1.8, eye_col, 0.35 * pulse);
        c.fill_circle(hx + 5.2, hy - 0.1, 1.6, eye_col, 0.35 * pulse);
        c.fill_circle(hx + 1.2, hy - 0.2, 1.15, eye_col, 1.0);
        c.fill_circle(hx + 5.2, hy - 0.1, 1.05, eye_col, 1.0);
    } else {
        c.fill_capsule(hx - 0.2, hy - 0.2, hx + 6.4, hy - 0.1, 0.5, eye_col, 0.55);
    }

    // Front arm + hanging bandage strip from wrist
    let (fe, fh) = if climbing {
        let reach = -step * 6.8;
        ((sh_x + 6.0, sh_y - 3.0 + reach * 0.5), (sh_x + 13.5, sh_y - 10.0 + reach))
    } else if dragged {
        ((sh_x + 6.5, sh_y - 5.0), (sh_x + 10.5, sh_y - 11.5))
    } else {
        let sway = -step * 2.4 + (p.anim_time * 3.0 + 1.0).sin() * 1.1;
        ((sh_x + 8.0, sh_y + 3.5 + sway * 0.5), (sh_x + 16.8, sh_y + 2.8 + sway))
    };
    limb(&mut c, (sh_x + 2.5, sh_y + 2.0), fe, 2.55, wrap, shade);
    limb(&mut c, fe, fh, 2.2, wrap, shade);
    bandage_stripes(&mut c, (sh_x + 2.5, sh_y + 2.0), fh, 2.1, 3, seam);
    // Little dangling wrap from wrist
    let hang = (p.anim_time * 5.0).sin() * 2.2;
    c.fill_capsule(fh.0 - 0.5, fh.1 + 1.0, fh.0 - 1.5 + hang, fh.1 + 9.0, 1.4, INK, 0.95);
    c.fill_capsule(fh.0 - 0.5, fh.1 + 1.0, fh.0 - 1.5 + hang, fh.1 + 9.0, 0.85, wrap, 1.0);
}

/// Ma sói (Werewolf) — periodically transforms between 4-legged Wolf form and bipedal hulking Werewolf form!
pub fn draw_werewolf(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (fur, fur_dark, belly, eye_col) = match variant {
        1 => ([78, 86, 102], [46, 52, 66], [148, 156, 172], [255, 196, 56]), // Midnight wolf
        2 => ([142, 148, 160], [96, 102, 114], [218, 222, 230], [116, 234, 255]), // Silver-moon alpha
        _ => ([112, 108, 104], [68, 64, 62], [186, 178, 164], [255, 206, 62]), // Classic timber werewolf
    };

    // 18-second transformation cycle:
    // 0.0..8.8  => 4-legged Wolf form (except climbing always uses bipedal Werewolf!)
    // 8.8..17.4 => Bipedal Werewolf form
    // Transformation moonlight flash around 8.0..9.6 and 16.6..18.0
    let cycle = (p.anim_time + variant as f32 * 4.7).rem_euclid(18.0);
    let climbing = p.pose == BirdPose::Climbing;
    let is_werewolf = climbing || (8.8..17.4).contains(&cycle);

    let transform_glow = if (8.0..9.6).contains(&cycle) {
        let u = (cycle - 8.0) / 1.6;
        (u * std::f32::consts::PI).sin()
    } else if cycle >= 16.6 {
        let u = (cycle - 16.6) / 1.4;
        (u * std::f32::consts::PI).sin()
    } else {
        0.0
    };

    // Back moonlight aura during transformation
    if transform_glow > 0.05 && !climbing {
        let ay = FOOT_Y - if is_werewolf { 29.0 } else { 19.0 };
        c.fill_circle(44.0, ay, 24.0 + transform_glow * 7.0, [146, 204, 255], 0.22 * transform_glow);
        c.fill_circle(44.0, ay, 15.0 + transform_glow * 4.0, [218, 242, 255], 0.28 * transform_glow);
    }

    if is_werewolf {
        draw_werewolf_biped(&mut c, p, fur, fur_dark, belly, eye_col);
    } else {
        draw_wolf_quadruped(&mut c, p, fur, fur_dark, belly, eye_col);
    }

    // Foreground moonlight sparkles during transformation
    if transform_glow > 0.08 && !climbing {
        for i in 0..6 {
            let ang = p.anim_time * 4.5 + i as f32 * std::f32::consts::TAU / 6.0;
            let rad = 14.0 + transform_glow * 13.0;
            let sx = 44.0 + ang.cos() * rad;
            let sy = (FOOT_Y - 26.0) + ang.sin() * (rad * 0.85);
            c.fill_circle(sx, sy, 2.2 * transform_glow, [226, 246, 255], 0.9 * transform_glow);
        }
    }
}

fn draw_wolf_quadruped(
    c: &mut Canvas<'_>,
    p: &RenderParams,
    fur: [u8; 3],
    fur_dark: [u8; 3],
    belly: [u8; 3],
    eye_col: [u8; 3],
) {
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking { p.walk_phase.sin() } else { 0.0 };

    if !dragged {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, if sleeping { 17.0 } else { 15.5 }, 2.8, 0.0, [20, 20, 28], 0.30);
    }

    if sleeping {
        // Curled sleeping wolf
        let gy = FOOT_Y - 6.5;
        c.fill_ellipse_rot(42.0, gy, 15.5, 8.5, 0.0, INK, 1.0);
        c.fill_ellipse_rot(42.0, gy, 14.2, 7.3, 0.0, fur, 1.0);
        c.fill_ellipse_rot(41.0, gy + 2.5, 10.0, 3.8, 0.0, belly, 0.9);
        // Fluffy tail wrapped around
        c.fill_capsule(28.0, gy + 1.5, 39.0, gy + 4.5, 4.2, INK, 1.0);
        c.fill_capsule(28.0, gy + 1.5, 39.0, gy + 4.5, 3.1, fur_dark, 1.0);
        // Resting head
        let hx = 54.0;
        let hy = gy - 1.0;
        c.fill_ellipse_rot(hx, hy, 7.8, 6.4, 0.12, INK, 1.0);
        c.fill_ellipse_rot(hx, hy, 6.6, 5.3, 0.12, fur, 1.0);
        c.fill_ellipse_rot(hx + 6.5, hy + 1.8, 4.2, 2.5, 0.1, fur, 1.0);
        c.fill_circle(hx + 10.2, hy + 1.2, 1.3, INK, 1.0);
        c.fill_triangle((hx - 2.0, hy - 10.0), (hx - 5.2, hy - 3.5), (hx + 0.5, hy - 4.0), INK, 1.0);
        c.fill_triangle((hx - 2.0, hy - 8.6), (hx - 4.2, hy - 4.0), (hx - 0.2, hy - 4.2), fur_dark, 1.0);
        c.fill_capsule(hx + 1.2, hy - 0.5, hx + 4.2, hy - 0.2, 0.65, INK, 1.0);
        return;
    }

    let bob = if walking { -p.walk_phase.sin().abs() * 2.0 } else { (p.anim_time * 2.5).sin() * 0.6 };
    let body_y = FOOT_Y - 16.5 + bob;
    let rear_x = 32.0;
    let front_x = 53.0;

    // Bushy wolf tail
    let tail_wag = (p.anim_time * 4.5 + p.walk_phase).sin() * 3.5;
    let t1 = (rear_x - 10.0, body_y - 3.5 + tail_wag * 0.5);
    let t2 = (rear_x - 17.5, body_y - 7.5 + tail_wag);
    c.fill_capsule(rear_x - 3.0, body_y - 1.0, t1.0, t1.1, 4.4, INK, 1.0);
    c.fill_capsule(t1.0, t1.1, t2.0, t2.1, 3.8, INK, 1.0);
    c.fill_capsule(rear_x - 3.0, body_y - 1.0, t1.0, t1.1, 3.2, fur_dark, 1.0);
    c.fill_capsule(t1.0, t1.1, t2.0, t2.1, 2.7, belly, 1.0);

    // Far legs
    let s1 = -step;
    let s2 = step;
    let bl_foot = (rear_x - 1.0 + s1 * 6.5, FOOT_Y - 1.6 - s1.max(0.0) * 3.0);
    let fl_foot = (front_x - 1.0 + s2 * 6.5, FOOT_Y - 1.6 - s2.max(0.0) * 3.0);
    limb(c, (rear_x, body_y + 3.0), bl_foot, 2.4, fur_dark, fur_dark);
    limb(c, (front_x, body_y + 3.0), fl_foot, 2.3, fur_dark, fur_dark);

    // Torso
    c.fill_capsule(rear_x, body_y, front_x, body_y - 1.5, 9.2, INK, 1.0);
    c.fill_capsule(rear_x, body_y, front_x, body_y - 1.5, 8.0, fur, 1.0);
    // Dark dorsal ridge
    c.fill_capsule(rear_x + 1.0, body_y - 4.8, front_x - 1.0, body_y - 6.0, 3.6, fur_dark, 0.9);
    // Pale belly & chest ruff
    c.fill_ellipse_rot(42.5, body_y + 4.0, 11.5, 3.8, -0.05, belly, 0.92);
    c.fill_ellipse_rot(front_x + 2.0, body_y + 1.0, 6.2, 5.2, 0.25, belly, 0.92);

    // Near legs
    let nbl_foot = (rear_x + 2.0 + s2 * 6.5, FOOT_Y - 1.6 - s2.max(0.0) * 3.0);
    let nfl_foot = (front_x + 1.5 + s1 * 6.5, FOOT_Y - 1.6 - s1.max(0.0) * 3.0);
    limb(c, (rear_x + 2.0, body_y + 3.5), nbl_foot, 2.6, fur, fur_dark);
    limb(c, (front_x + 1.5, body_y + 3.0), nfl_foot, 2.5, fur, fur_dark);

    // Neck & Wolf Head
    let hx = front_x + 8.5;
    let hy = body_y - 9.5;
    limb(c, (front_x + 1.0, body_y - 2.0), (hx - 2.0, hy + 2.0), 4.6, fur, fur_dark);
    // Pointed wolf ears
    c.fill_triangle((hx - 5.2, hy - 12.0), (hx - 7.8, hy - 3.5), (hx - 1.5, hy - 4.5), INK, 1.0);
    c.fill_triangle((hx - 5.0, hy - 10.4), (hx - 6.8, hy - 4.2), (hx - 2.4, hy - 4.8), fur_dark, 1.0);
    c.fill_triangle((hx + 0.5, hy - 12.2), (hx - 2.2, hy - 4.0), (hx + 3.8, hy - 4.5), INK, 1.0);
    c.fill_triangle((hx + 0.5, hy - 10.6), (hx - 1.4, hy - 4.5), (hx + 2.8, hy - 4.8), fur, 1.0);
    // Head cranium + snout
    c.fill_ellipse_rot(hx, hy, 8.2, 6.8, 0.08, INK, 1.0);
    c.fill_ellipse_rot(hx, hy, 7.0, 5.7, 0.08, fur, 1.0);
    c.fill_ellipse_rot(hx + 7.5, hy + 1.4, 5.2, 3.2, 0.06, INK, 1.0);
    c.fill_ellipse_rot(hx + 7.5, hy + 1.4, 4.1, 2.3, 0.06, fur, 1.0);
    c.fill_ellipse_rot(hx + 7.0, hy + 2.6, 3.4, 1.3, 0.04, belly, 0.95);
    c.fill_circle(hx + 11.4, hy + 0.6, 1.55, INK, 1.0);
    // Glowing wolf eye
    if !p.blink {
        c.fill_ellipse_rot(hx + 3.2, hy - 1.0, 1.75, 1.4, -0.18, INK, 1.0);
        c.fill_circle(hx + 3.3, hy - 1.0, 1.15, eye_col, 1.0);
    } else {
        c.fill_capsule(hx + 1.6, hy - 1.0, hx + 4.8, hy - 0.8, 0.55, INK, 1.0);
    }
}

fn draw_werewolf_biped(
    c: &mut Canvas<'_>,
    p: &RenderParams,
    fur: [u8; 3],
    fur_dark: [u8; 3],
    belly: [u8; 3],
    eye_col: [u8; 3],
) {
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let climbing = p.pose == BirdPose::Climbing;
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking || climbing { p.walk_phase.sin() } else { 0.0 };

    if !dragged && !climbing {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, if sleeping { 17.5 } else { 13.5 }, 2.9, 0.0, [20, 20, 28], 0.32);
    }

    if sleeping {
        draw_wolf_quadruped(c, p, fur, fur_dark, belly, eye_col);
        return;
    }

    let bob = if climbing {
        (p.walk_phase * 2.0).sin() * 1.5
    } else if walking {
        -p.walk_phase.sin().abs() * 2.6
    } else {
        (p.anim_time * 2.4).sin() * 0.8
    };

    let cx = 43.0;
    let hip_y = FOOT_Y - 19.5 + bob;
    let sh_x = cx + 4.0;
    let sh_y = hip_y - 18.5;

    // Bushy tail behind hips
    let wag = (p.anim_time * 4.0 + p.walk_phase).sin() * 3.0;
    c.fill_capsule(cx - 5.0, hip_y + 1.0, cx - 16.5, hip_y - 4.0 + wag, 4.2, INK, 1.0);
    c.fill_capsule(cx - 5.0, hip_y + 1.0, cx - 16.5, hip_y - 4.0 + wag, 3.0, fur_dark, 1.0);

    // Back leg
    let (bk, bf) = if climbing {
        let r = -step * 5.5;
        ((cx + 3.0, hip_y + 6.5 + r * 0.5), (cx + 11.0, hip_y + 13.5 + r))
    } else {
        let s = -step;
        let lift = (-step).max(0.0) * 3.0;
        ((cx - 3.0 + s * 4.5, hip_y + 9.0 - lift * 0.4), (cx - 2.5 + s * 7.5, FOOT_Y - 1.8 - lift))
    };
    limb(c, (cx - 2.0, hip_y + 1.0), bk, 3.2, fur_dark, fur_dark);
    limb(c, bk, bf, 2.7, fur_dark, fur_dark);

    // Back clawed arm
    let (be, bh) = if climbing {
        let r = step * 7.2;
        ((sh_x + 4.5, sh_y - 3.5 + r * 0.5), (sh_x + 12.5, sh_y - 11.5 + r))
    } else {
        let sw = step * 6.5;
        ((sh_x + 4.0 + sw * 0.5, sh_y + 7.5), (sh_x + 9.0 + sw, sh_y + 14.5))
    };
    limb(c, (sh_x, sh_y + 1.0), be, 3.0, fur_dark, fur_dark);
    limb(c, be, bh, 2.6, fur_dark, fur_dark);

    // Hulking furry torso + torn dark shorts
    c.fill_capsule(cx, hip_y, sh_x, sh_y, 9.6, INK, 1.0);
    c.fill_capsule(cx, hip_y, sh_x, sh_y, 8.4, fur_dark, 1.0);
    c.fill_capsule(cx - 0.5, hip_y - 0.5, sh_x - 0.5, sh_y - 0.5, 7.1, fur, 1.0);
    // Broad chest ruff
    c.fill_ellipse_rot(sh_x + 1.5, sh_y + 4.5, 6.2, 6.8, 0.18, belly, 0.88);
    // Torn purple-charcoal shorts
    c.fill_ellipse_rot(cx + 0.5, hip_y + 1.5, 7.8, 5.2, 0.0, INK, 1.0);
    c.fill_ellipse_rot(cx + 0.5, hip_y + 1.5, 6.6, 4.1, 0.0, [68, 50, 82], 1.0);

    // Front leg
    let (fk, ff) = if climbing {
        let r = step * 5.5;
        ((cx + 5.0, hip_y + 6.5 + r * 0.5), (cx + 13.0, hip_y + 13.5 + r))
    } else {
        let s = step;
        let lift = step.max(0.0) * 3.0;
        ((cx + 2.5 + s * 4.5, hip_y + 9.0 - lift * 0.4), (cx + 3.0 + s * 7.5, FOOT_Y - 1.8 - lift))
    };
    limb(c, (cx + 2.0, hip_y + 1.0), fk, 3.3, fur, fur_dark);
    limb(c, fk, ff, 2.8, fur, fur_dark);
    // Claws on foot
    c.fill_capsule(ff.0, ff.1, ff.0 + 4.8, ff.1 + 0.4, 1.9, INK, 1.0);
    c.fill_capsule(ff.0 + 3.2, ff.1 - 0.2, ff.0 + 5.4, ff.1 + 0.2, 0.7, [236, 232, 224], 1.0);

    // Fierce Werewolf Head
    let hx = sh_x + 3.2;
    let hy = sh_y - 10.0;
    // Pointed ears
    c.fill_triangle((hx - 5.2, hy - 13.5), (hx - 8.2, hy - 3.5), (hx - 1.4, hy - 4.8), INK, 1.0);
    c.fill_triangle((hx - 5.0, hy - 11.6), (hx - 7.0, hy - 4.4), (hx - 2.4, hy - 5.0), fur_dark, 1.0);
    c.fill_triangle((hx + 0.8, hy - 13.8), (hx - 2.0, hy - 4.2), (hx + 4.4, hy - 4.8), INK, 1.0);
    c.fill_triangle((hx + 0.8, hy - 12.0), (hx - 1.2, hy - 4.8), (hx + 3.4, hy - 5.0), fur, 1.0);
    // Cranium + snout + fangs
    c.fill_ellipse_rot(hx, hy, 9.2, 8.0, 0.1, INK, 1.0);
    c.fill_ellipse_rot(hx, hy, 8.0, 6.8, 0.1, fur, 1.0);
    c.fill_ellipse_rot(hx + 7.8, hy + 1.8, 5.6, 3.6, 0.08, INK, 1.0);
    c.fill_ellipse_rot(hx + 7.8, hy + 1.8, 4.5, 2.6, 0.08, fur, 1.0);
    c.fill_circle(hx + 12.2, hy + 0.8, 1.65, INK, 1.0);
    // Tiny white fang
    c.fill_triangle((hx + 8.6, hy + 5.6), (hx + 7.5, hy + 3.0), (hx + 9.8, hy + 3.0), [245, 245, 240], 1.0);
    // Glowing fierce eye
    if !p.blink {
        c.fill_circle(hx + 3.2, hy - 1.2, 2.1, eye_col, 0.35);
        c.fill_circle(hx + 3.2, hy - 1.2, 1.3, eye_col, 1.0);
    }

    // Front muscular clawed arm
    let (fe, fh) = if climbing {
        let r = -step * 7.2;
        ((sh_x + 6.0, sh_y - 3.0 + r * 0.5), (sh_x + 14.0, sh_y - 11.0 + r))
    } else {
        let sw = -step * 6.5;
        ((sh_x + 4.5 + sw * 0.45, sh_y + 7.8), (sh_x + 10.5 + sw, sh_y + 14.0))
    };
    limb(c, (sh_x + 2.5, sh_y + 1.5), fe, 3.2, fur, fur_dark);
    limb(c, fe, fh, 2.8, fur, fur_dark);
    // Three sharp claws
    for cl in -1..=1 {
        let dy = cl as f32 * 1.5;
        c.fill_capsule(fh.0 + 1.2, fh.1 + dy, fh.0 + 4.2, fh.1 + dy + 1.2, 0.65, [238, 236, 228], 1.0);
    }
}

/// Phù thủy cưỡi chổi (Witch riding a broomstick) — flies across the screen with trailing magic sparkles.
pub fn draw_witch(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (robe, robe_dark, accent, spark) = match variant {
        1 => ([116, 36, 58], [72, 22, 38], [236, 184, 62], [255, 138, 186]), // Crimson witch
        2 => ([42, 92, 68], [26, 58, 44], [224, 198, 72], [136, 252, 168]),  // Swamp emerald witch
        _ => ([74, 44, 118], [44, 26, 74], [242, 188, 56], [198, 138, 255]), // Classic purple witch
    };
    let skin = [184, 214, 152];
    let skin_shade = [142, 174, 114];
    let wood = [126, 82, 44];
    let wood_hi = [164, 112, 66];
    let straw = [220, 176, 82];
    let straw_dark = [166, 126, 48];
    let hair = [34, 26, 42];

    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged | BirdPose::Falling);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);

    let bob = if flying {
        (p.anim_time * 5.2).sin() * 3.0
    } else if walking {
        -p.walk_phase.sin().abs() * 2.0
    } else if sleeping {
        0.0
    } else {
        (p.anim_time * 2.6).sin() * 1.1
    };

    if !flying {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, 22.0, 2.8, 0.0, [20, 20, 28], 0.30);
    }

    // Broomstick coordinates: angled upward slightly when flying, horizontal near ground when perched/sleeping
    let broom_y = if flying { 56.0 + bob } else { FOOT_Y - 8.5 + bob * 0.6 };
    let tilt_dy = if flying { -4.5 + (p.anim_time * 5.2).cos() * 1.2 } else { 0.0 };
    let tail_pt = (16.0, broom_y - tilt_dy);
    let tip_pt = (72.0, broom_y + tilt_dy);

    // Trailing magic sparkles behind broom when flying
    if flying {
        for i in 0..5 {
            let phase = (p.anim_time * 2.8 + i as f32 * 0.21).fract();
            let sx = tail_pt.0 - 4.0 - phase * 14.0;
            let sy = tail_pt.1 + (phase * 7.0 + i as f32).sin() * 4.5;
            let a = (1.0 - phase) * 0.9;
            let r = (2.1 - phase * 1.2).max(0.6);
            c.fill_circle(sx, sy, r * 1.9, spark, a * 0.32);
            c.fill_circle(sx, sy, r, [255, 246, 214], a);
        }
    }

    // Broom bristles (fanned golden straw at the back)
    let bristle_base = (tail_pt.0 + 7.0, tail_pt.1 + tilt_dy * 0.25);
    c.fill_triangle(
        (bristle_base.0 + 1.5, bristle_base.1),
        (tail_pt.0 - 9.0, tail_pt.1 - 8.2),
        (tail_pt.0 - 9.0, tail_pt.1 + 8.2),
        INK,
        1.0,
    );
    c.fill_triangle(
        (bristle_base.0 + 0.5, bristle_base.1),
        (tail_pt.0 - 7.5, tail_pt.1 - 6.8),
        (tail_pt.0 - 7.5, tail_pt.1 + 6.8),
        straw_dark,
        1.0,
    );
    c.fill_triangle(
        (bristle_base.0, bristle_base.1),
        (tail_pt.0 - 6.8, tail_pt.1 - 4.8),
        (tail_pt.0 - 6.8, tail_pt.1 + 4.8),
        straw,
        1.0,
    );
    for k in -2..=2 {
        let off = k as f32 * 2.4;
        c.fill_capsule(
            bristle_base.0 - 1.0,
            bristle_base.1 + off * 0.25,
            tail_pt.0 - 7.5,
            tail_pt.1 + off,
            0.45,
            [128, 92, 34],
            0.85,
        );
    }

    // Broomstick wooden handle
    c.fill_capsule(bristle_base.0, bristle_base.1, tip_pt.0, tip_pt.1, 3.0, INK, 1.0);
    c.fill_capsule(bristle_base.0, bristle_base.1, tip_pt.0, tip_pt.1, 1.9, wood, 1.0);
    c.fill_capsule(bristle_base.0 + 1.0, bristle_base.1 - 0.6, tip_pt.0 - 1.0, tip_pt.1 - 0.6, 0.7, wood_hi, 0.85);
    // Binding collar around bristles
    c.fill_capsule(bristle_base.0 + 0.5, bristle_base.1 - 3.6, bristle_base.0 + 0.5, bristle_base.1 + 3.6, 1.7, INK, 1.0);
    c.fill_capsule(bristle_base.0 + 0.5, bristle_base.1 - 3.0, bristle_base.0 + 0.5, bristle_base.1 + 3.0, 1.0, accent, 1.0);

    // Small glowing lantern / magic orb hanging from broom tip
    let l_sway = (p.anim_time * 4.0).sin() * 1.4;
    let orb = (tip_pt.0 - 2.0 + l_sway, tip_pt.1 + 6.5);
    c.fill_capsule(tip_pt.0 - 2.0, tip_pt.1 + 1.0, orb.0, orb.1 - 1.5, 0.6, INK, 0.9);
    c.fill_circle(orb.0, orb.1, 4.4, accent, 0.28);
    c.fill_circle(orb.0, orb.1, 2.3, INK, 1.0);
    c.fill_circle(orb.0, orb.1, 1.6, [255, 240, 168], 1.0);

    // Witch seated on the broomstick
    let seat_x = 43.0;
    let seat_y = broom_y - 2.0;

    if sleeping {
        // Curled napping on top of her broomstick
        c.fill_ellipse_rot(seat_x, seat_y - 5.5, 11.5, 7.0, 0.05, INK, 1.0);
        c.fill_ellipse_rot(seat_x, seat_y - 5.5, 10.2, 5.8, 0.05, robe, 1.0);
        // Pointed hat resting tilted forward
        let hx = seat_x + 5.5;
        let hy = seat_y - 10.5;
        c.fill_ellipse_rot(hx, hy + 1.0, 10.5, 3.0, 0.22, INK, 1.0);
        c.fill_ellipse_rot(hx, hy + 1.0, 9.2, 2.0, 0.22, robe_dark, 1.0);
        c.fill_triangle((hx - 6.0, hy - 14.0), (hx - 5.5, hy + 0.5), (hx + 6.0, hy + 1.5), INK, 1.0);
        c.fill_triangle((hx - 5.2, hy - 12.2), (hx - 4.4, hy + 0.2), (hx + 4.8, hy + 1.0), robe, 1.0);
        return;
    }

    // Dangling witch boots below broomstick
    let kick = if flying { (p.anim_time * 6.0).sin() * 2.2 } else if walking { p.walk_phase.sin() * 3.0 } else { 0.0 };
    c.fill_capsule(seat_x - 2.5, seat_y + 1.0, seat_x - 5.5 + kick, seat_y + 8.5, 2.5, INK, 1.0);
    c.fill_capsule(seat_x - 2.5, seat_y + 1.0, seat_x - 5.5 + kick, seat_y + 8.5, 1.6, [34, 28, 44], 1.0);
    c.fill_capsule(seat_x - 5.5 + kick, seat_y + 8.5, seat_x - 1.5 + kick, seat_y + 9.0, 1.8, INK, 1.0);

    // Fluttering cape behind her
    let cape_wave = (p.anim_time * 7.5).sin() * 3.2;
    let cape_tip = (seat_x - 19.5, seat_y - 4.5 + cape_wave);
    c.fill_triangle(
        (seat_x + 1.5, seat_y - 14.5),
        (seat_x - 5.5, seat_y + 1.5),
        cape_tip,
        INK,
        1.0,
    );
    c.fill_triangle(
        (seat_x + 1.0, seat_y - 13.4),
        (seat_x - 4.8, seat_y + 0.5),
        (cape_tip.0 + 1.8, cape_tip.1),
        robe_dark,
        1.0,
    );

    // Torso robe
    let sh_x = seat_x + 3.2;
    let sh_y = seat_y - 14.0;
    c.fill_capsule(seat_x - 0.5, seat_y - 1.0, sh_x, sh_y, 7.2, INK, 1.0);
    c.fill_capsule(seat_x - 0.5, seat_y - 1.0, sh_x, sh_y, 6.0, robe, 1.0);
    // Gold sash belt
    c.fill_capsule(seat_x - 4.2, seat_y - 5.2, seat_x + 5.5, seat_y - 4.8, 1.4, accent, 1.0);

    // Witch Head (greenish-ivory face + hair + crooked nose)
    let hx = sh_x + 1.8;
    let hy = sh_y - 9.5;
    // Flowing dark hair behind head
    c.fill_ellipse_rot(hx - 4.2, hy + 1.5, 5.2, 6.8, 0.25, INK, 1.0);
    c.fill_ellipse_rot(hx - 4.0, hy + 1.5, 4.2, 5.6, 0.25, hair, 1.0);
    // Face
    c.fill_ellipse_rot(hx, hy, 7.6, 7.0, 0.06, INK, 1.0);
    c.fill_ellipse_rot(hx, hy, 6.5, 5.9, 0.06, skin_shade, 1.0);
    c.fill_ellipse_rot(hx - 0.4, hy - 0.4, 5.6, 5.0, 0.06, skin, 1.0);
    // Classic sharp witch nose
    c.fill_triangle((hx + 9.2, hy + 1.2), (hx + 5.2, hy - 1.4), (hx + 5.2, hy + 2.2), INK, 1.0);
    c.fill_triangle((hx + 8.0, hy + 1.1), (hx + 5.0, hy - 0.7), (hx + 5.0, hy + 1.6), skin, 1.0);
    // Expressive eye + sly smile
    if !p.blink {
        c.fill_circle(hx + 2.6, hy - 1.2, 1.45, INK, 1.0);
        c.fill_circle(hx + 2.9, hy - 1.5, 0.55, [255, 248, 220], 1.0);
    } else {
        c.fill_capsule(hx + 1.2, hy - 1.2, hx + 4.0, hy - 1.2, 0.5, INK, 1.0);
    }
    c.fill_capsule(hx + 1.5, hy + 3.0, hx + 4.8, hy + 2.4, 0.55, INK, 0.9);

    // Iconic Pointed Witch Hat with gold buckle band!
    let brim_y = hy - 5.6;
    c.fill_ellipse_rot(hx, brim_y, 13.8, 3.6, -0.06, INK, 1.0);
    c.fill_ellipse_rot(hx, brim_y, 12.4, 2.5, -0.06, robe_dark, 1.0);
    // Crooked cone crown
    let hat_mid = (hx - 1.5, brim_y - 12.0);
    let hat_tip = (hx - 9.8, brim_y - 16.5);
    c.fill_triangle((hat_mid.0, hat_mid.1), (hx - 7.5, brim_y), (hx + 7.0, brim_y), INK, 1.0);
    c.fill_triangle((hat_mid.0, hat_mid.1 + 1.2), (hx - 6.2, brim_y - 0.3), (hx + 5.8, brim_y - 0.3), robe, 1.0);
    c.fill_triangle((hat_tip.0, hat_tip.1), (hat_mid.0 - 2.6, hat_mid.1 + 1.2), (hat_mid.0 + 3.4, hat_mid.1 + 2.2), INK, 1.0);
    c.fill_triangle((hat_tip.0 + 1.4, hat_tip.1 + 0.8), (hat_mid.0 - 1.8, hat_mid.1 + 1.4), (hat_mid.0 + 2.4, hat_mid.1 + 2.2), robe, 1.0);
    // Gold hat band + buckle
    c.fill_capsule(hx - 6.0, brim_y - 1.6, hx + 5.8, brim_y - 1.8, 1.35, accent, 1.0);
    c.fill_ellipse_rot(hx + 2.5, brim_y - 1.8, 2.0, 1.8, 0.0, INK, 1.0);
    c.fill_ellipse_rot(hx + 2.5, brim_y - 1.8, 1.2, 1.1, 0.0, [255, 238, 146], 1.0);

    // Front arm holding broomstick firmly
    let hand = (seat_x + 12.5, broom_y + tilt_dy * 0.45);
    limb(&mut c, (sh_x + 1.8, sh_y + 2.5), hand, 2.2, robe, robe_dark);
    c.fill_circle(hand.0, hand.1, 2.2, INK, 1.0);
    c.fill_circle(hand.0, hand.1, 1.4, skin, 1.0);
}

/// Bí ngô mặt quỷ (Jack-o'-lantern) — bouncing spooky pumpkin with glowing carved evil face and climbing vines.
pub fn draw_pumpkin(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (body, rib_dark, hi, glow_col) = match variant {
        1 => ([226, 224, 214], [166, 166, 158], [248, 248, 242], [114, 238, 255]), // Ghost-white pumpkin + cyan fire
        2 => ([108, 72, 146], [68, 42, 98], [148, 108, 192], [156, 252, 108]),     // Cursed violet pumpkin + toxic green
        _ => ([236, 118, 28], [174, 68, 14], [255, 174, 64], [255, 220, 68]),      // Classic Halloween orange + gold fire
    };
    let stem_dark = [44, 86, 36];
    let stem_hi = [84, 138, 62];

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let climbing = p.pose == BirdPose::Climbing;
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);

    let hop = if walking {
        p.walk_phase.sin().abs() * 8.5
    } else if climbing {
        (p.walk_phase * 2.0).sin() * 2.0
    } else if dragged {
        (p.anim_time * 14.0).sin() * 2.0
    } else {
        (p.anim_time * 2.6).sin().abs() * 1.4
    };
    let squash = if sleeping {
        0.86
    } else if walking {
        let s = p.walk_phase.sin().abs();
        0.90 + s * 0.16
    } else {
        1.0
    };
    let tilt = if walking {
        p.walk_phase.cos() * 0.14
    } else if climbing {
        (p.walk_phase).sin() * 0.10
    } else {
        0.0
    };

    if !dragged && !climbing {
        let sh_r = (17.0 - hop * 0.45).max(10.0);
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, sh_r, 3.0, 0.0, [20, 20, 28], 0.32);
    }

    let cx = 44.0;
    let ry = 16.5 * squash;
    let rx = 20.5 / squash.sqrt();
    let cy = FOOT_Y - ry - hop + if sleeping { 1.2 } else { 0.0 };

    // Climbing pumpkin vines grabbing the vertical rotting tree trunk!
    if climbing {
        let r1 = p.walk_phase.sin() * 7.0;
        let r2 = -r1;
        for (y_off, reach) in [(-7.0, r1), (6.0, r2)] {
            let p0 = (cx + 12.0, cy + y_off);
            let p1 = (cx + 22.0, cy + y_off - 6.0 + reach);
            c.fill_capsule(p0.0, p0.1, p1.0, p1.1, 2.1, INK, 1.0);
            c.fill_capsule(p0.0, p0.1, p1.0, p1.1, 1.2, stem_hi, 1.0);
            c.fill_circle(p1.0, p1.1, 2.2, stem_dark, 1.0);
        }
    }

    // Twisted dark green stem + curly vine tendril on top
    let stem_base = (cx - tilt * 12.0, cy - ry + 1.5);
    let stem_mid = (stem_base.0 - 2.0, stem_base.1 - 6.5);
    let stem_tip = (stem_base.0 - 6.5, stem_base.1 - 10.0);
    c.fill_capsule(stem_base.0, stem_base.1, stem_mid.0, stem_mid.1, 3.6, INK, 1.0);
    c.fill_capsule(stem_mid.0, stem_mid.1, stem_tip.0, stem_tip.1, 2.7, INK, 1.0);
    c.fill_capsule(stem_base.0, stem_base.1, stem_mid.0, stem_mid.1, 2.4, stem_dark, 1.0);
    c.fill_capsule(stem_mid.0, stem_mid.1, stem_tip.0, stem_tip.1, 1.6, stem_hi, 1.0);
    // Little curly vine beside stem
    let curl = (p.anim_time * 3.5).sin() * 1.2;
    c.fill_capsule(stem_base.0 + 2.0, stem_base.1 - 1.5, stem_base.0 + 9.0, stem_base.1 - 5.5 + curl, 1.3, INK, 0.95);
    c.fill_capsule(stem_base.0 + 2.0, stem_base.1 - 1.5, stem_base.0 + 9.0, stem_base.1 - 5.5 + curl, 0.75, stem_hi, 1.0);

    // Outer pumpkin silhouette & ribs (layered lobes for authentic ribbed shape!)
    // Back outer lobes
    c.fill_ellipse_rot(cx - rx * 0.42, cy, rx * 0.62 + 1.4, ry * 0.94 + 1.4, tilt - 0.12, INK, 1.0);
    c.fill_ellipse_rot(cx + rx * 0.42, cy, rx * 0.62 + 1.4, ry * 0.94 + 1.4, tilt + 0.12, INK, 1.0);
    c.fill_ellipse_rot(cx, cy, rx * 0.72 + 1.4, ry + 1.4, tilt, INK, 1.0);

    // Shaded side lobes
    c.fill_ellipse_rot(cx - rx * 0.42, cy, rx * 0.60, ry * 0.92, tilt - 0.12, rib_dark, 1.0);
    c.fill_ellipse_rot(cx + rx * 0.42, cy, rx * 0.60, ry * 0.92, tilt + 0.12, rib_dark, 1.0);
    c.fill_ellipse_rot(cx - rx * 0.44, cy - 0.6, rx * 0.52, ry * 0.84, tilt - 0.12, body, 1.0);
    c.fill_ellipse_rot(cx + rx * 0.44, cy - 0.6, rx * 0.52, ry * 0.84, tilt + 0.12, body, 1.0);

    // Center front lobe + glossy highlight
    c.fill_ellipse_rot(cx, cy, rx * 0.64, ry * 0.98, tilt, rib_dark, 1.0);
    c.fill_ellipse_rot(cx, cy - 0.4, rx * 0.56, ry * 0.92, tilt, body, 1.0);
    c.fill_ellipse_rot(cx - 3.5, cy - ry * 0.45, rx * 0.28, ry * 0.22, tilt - 0.25, hi, 0.72);

    // Flickering inner candlelight intensity
    let flicker = if sleeping {
        0.30
    } else {
        0.78 + 0.22 * (p.anim_time * 11.0).sin() * (p.anim_time * 4.3).cos()
    };
    let core_glow = [255, 250, 206];
    let fx = cx + 2.0; // slightly forward toward facing_right

    // Soft firelight halo around carved eyes & mouth
    if !sleeping {
        c.fill_circle(fx - 4.2, cy - 3.2, 6.0, glow_col, 0.22 * flicker);
        c.fill_circle(fx + 5.8, cy - 3.2, 5.5, glow_col, 0.22 * flicker);
        c.fill_ellipse_rot(fx + 0.8, cy + 5.6, 11.5, 4.8, tilt, glow_col, 0.20 * flicker);
    }

    // Carved menacing angled triangular eyes!
    if sleeping || p.blink {
        c.fill_capsule(fx - 7.2, cy - 2.5, fx - 1.4, cy - 1.2, 1.1, INK, 1.0);
        c.fill_capsule(fx + 2.6, cy - 1.2, fx + 8.0, cy - 2.5, 1.1, INK, 1.0);
        c.fill_capsule(fx - 6.5, cy - 2.4, fx - 2.0, cy - 1.4, 0.45, glow_col, 0.55);
        c.fill_capsule(fx + 3.2, cy - 1.4, fx + 7.4, cy - 2.4, 0.45, glow_col, 0.55);
    } else {
        // Left evil eye
        c.fill_triangle((fx - 8.2, cy - 6.2), (fx - 0.6, cy - 1.5), (fx - 6.6, cy + 0.2), INK, 1.0);
        c.fill_triangle((fx - 7.1, cy - 5.0), (fx - 1.7, cy - 1.7), (fx - 5.9, cy - 0.6), glow_col, flicker);
        c.fill_circle(fx - 4.8, cy - 2.2, 1.2, core_glow, flicker);
        // Right evil eye
        c.fill_triangle((fx + 9.2, cy - 6.2), (fx + 2.2, cy - 1.5), (fx + 7.8, cy + 0.2), INK, 1.0);
        c.fill_triangle((fx + 8.1, cy - 5.0), (fx + 3.2, cy - 1.7), (fx + 7.1, cy - 0.6), glow_col, flicker);
        c.fill_circle(fx + 5.8, cy - 2.2, 1.1, core_glow, flicker);
    }

    // Carved triangular nose
    c.fill_triangle((fx + 0.8, cy - 0.4), (fx - 1.2, cy + 2.6), (fx + 2.8, cy + 2.6), INK, 1.0);
    c.fill_triangle((fx + 0.8, cy + 0.4), (fx - 0.4, cy + 2.2), (fx + 2.0, cy + 2.2), glow_col, flicker * 0.9);

    // Carved jagged evil Jack-o'-lantern grin!
    c.fill_ellipse_rot(fx + 0.8, cy + 6.4, 10.6, 4.4, tilt, INK, 1.0);
    c.fill_ellipse_rot(fx + 0.8, cy + 6.4, 9.4, 3.2, tilt, glow_col, flicker);
    c.fill_ellipse_rot(fx + 0.8, cy + 6.6, 7.2, 1.7, tilt, core_glow, flicker * 0.85);
    // Jagged pumpkin teeth cutting into the grin (top & bottom)
    for tx in [fx - 4.2, fx + 0.8, fx + 5.6] {
        c.fill_triangle((tx, cy + 6.2), (tx - 1.8, cy + 2.8), (tx + 1.8, cy + 2.8), body, 1.0);
    }
    for tx in [fx - 1.8, fx + 3.4] {
        c.fill_triangle((tx, cy + 6.8), (tx - 1.7, cy + 10.2), (tx + 1.7, cy + 10.2), body, 1.0);
    }
}
