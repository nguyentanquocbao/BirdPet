use super::{BirdPose, Canvas, RenderParams, CANVAS_SIZE, FOOT_Y};

const INK: [u8; 3] = [38, 28, 24];

fn leg(c: &mut Canvas<'_>, hip: (f32, f32), knee: (f32, f32), hoof: (f32, f32), r: f32, coat: [u8; 3], hoof_col: [u8; 3]) {
    c.fill_capsule(hip.0, hip.1, knee.0, knee.1, r + 1.15, INK, 1.0);
    c.fill_capsule(knee.0, knee.1, hoof.0, hoof.1, r * 0.92 + 1.1, INK, 1.0);
    c.fill_capsule(hip.0, hip.1, knee.0, knee.1, r, coat, 1.0);
    c.fill_capsule(knee.0, knee.1, hoof.0, hoof.1, r * 0.88, coat, 1.0);
    c.fill_ellipse_rot(hoof.0 + 0.6, hoof.1 + 0.4, 2.5, 1.8, 0.0, INK, 1.0);
    c.fill_ellipse_rot(hoof.0 + 0.6, hoof.1 + 0.4, 1.6, 1.1, 0.0, hoof_col, 1.0);
}

pub fn draw(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    // 4 horse coat variants: chestnut, snow white, dark bay, golden palomino
    let (coat, shade, mane, muzzle, hoof) = match p.palette_idx % 4 {
        1 => ([242, 240, 236], [202, 200, 198], [216, 212, 206], [228, 202, 196], [84, 78, 76]),
        2 => ([92, 58, 40], [62, 38, 26], [34, 24, 22], [116, 82, 62], [38, 32, 30]),
        3 => ([226, 178, 102], [186, 136, 68], [248, 236, 198], [236, 200, 148], [68, 54, 44]),
        _ => ([168, 96, 56], [126, 68, 38], [58, 36, 26], [192, 132, 92], [52, 42, 38]),
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let climbing = p.pose == BirdPose::Climbing;
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let pecking = matches!(p.pose, BirdPose::Pecking);
    let singing = matches!(p.pose, BirdPose::Singing | BirdPose::WingStretch);

    let step = if walking || climbing { p.walk_phase.sin() } else { 0.0 };
    let bob = if climbing {
        (p.walk_phase * 2.0).sin() * 1.5
    } else if walking {
        -p.walk_phase.sin().abs() * 2.2
    } else if singing {
        -(p.anim_time * 8.0).sin().abs() * 2.2
    } else {
        (p.anim_time * 2.2).sin() * 0.5
    };

    if !dragged && !climbing {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, if sleeping { 20.0 } else { 18.0 }, 2.8, 0.0, [20, 24, 30], 0.28);
    }

    if sleeping {
        // Lying down resting on the meadow
        let gy = FOOT_Y - 7.5;
        c.fill_ellipse_rot(42.0, gy, 17.5, 9.5, 0.04, INK, 1.0);
        c.fill_ellipse_rot(42.0, gy, 16.0, 8.2, 0.04, shade, 1.0);
        c.fill_ellipse_rot(41.5, gy - 1.2, 14.5, 6.8, 0.04, coat, 1.0);
        // Flowing tail curled behind
        c.fill_capsule(26.0, gy - 1.0, 21.0, gy + 5.5, 3.2, INK, 1.0);
        c.fill_capsule(26.0, gy - 1.0, 21.5, gy + 5.0, 2.2, mane, 1.0);
        // Tucked front legs
        c.fill_capsule(52.0, gy + 4.0, 58.0, FOOT_Y - 2.0, 2.6, INK, 1.0);
        c.fill_capsule(52.0, gy + 4.0, 57.5, FOOT_Y - 2.0, 1.6, coat, 1.0);
        // Resting neck & head
        c.fill_capsule(53.0, gy - 3.0, 60.0, gy - 6.5, 5.2, INK, 1.0);
        c.fill_capsule(53.0, gy - 3.0, 60.0, gy - 6.5, 4.0, coat, 1.0);
        draw_head(&mut c, 63.0, gy - 5.5, 0.28, true, coat, shade, mane, muzzle);
        return;
    }

    let cx = 42.0;
    let body_y = FOOT_Y - 23.0 + bob;
    let body_tilt = if singing { -0.14 } else { 0.0 };

    // Flowing tail (swishing gently)
    let tail_sway = (p.anim_time * 4.5 + p.walk_phase).sin() * 3.5;
    let tail_root = (cx - 14.5, body_y - 2.0);
    let tail_mid = (tail_root.0 - 5.5, tail_root.1 + 7.5 + tail_sway * 0.4);
    let tail_tip = (tail_root.0 - 7.5 + tail_sway, tail_root.1 + 16.5);
    c.fill_capsule(tail_root.0, tail_root.1, tail_mid.0, tail_mid.1, 3.6, INK, 1.0);
    c.fill_capsule(tail_mid.0, tail_mid.1, tail_tip.0, tail_tip.1, 3.1, INK, 1.0);
    c.fill_capsule(tail_root.0, tail_root.1, tail_mid.0, tail_mid.1, 2.4, mane, 1.0);
    c.fill_capsule(tail_mid.0, tail_mid.1, tail_tip.0, tail_tip.1, 2.0, mane, 1.0);

    // Back-side legs (darker shade) — high knee-lift stepping when climbing stairs!
    let (bh_knee, bh_hoof, bf_knee, bf_hoof) = if dragged {
        let k = (p.anim_time * 14.0).sin() * 5.0;
        ((cx - 10.0, body_y + 11.0), (cx - 12.0 + k, body_y + 21.0),
         (cx + 9.0, body_y + 11.0), (cx + 11.0 - k, body_y + 21.0))
    } else {
        let high = if climbing { 1.85 } else { 1.0 };
        let lift_h = (-step).max(0.0) * 3.5 * high;
        let lift_f = step.max(0.0) * 4.0 * high;
        ((cx - 10.5 - step * 4.2, body_y + 11.2 - lift_h * 0.65), (cx - 11.5 - step * 7.5, FOOT_Y - 1.8 - lift_h),
         (cx + 8.5 + step * 4.5, body_y + 10.8 - lift_f * 0.72), (cx + 9.5 + step * 7.8, FOOT_Y - 1.8 - lift_f))
    };
    leg(&mut c, (cx - 10.5, body_y + 3.0), bh_knee, bh_hoof, 2.2, shade, hoof);
    leg(&mut c, (cx + 8.5, body_y + 3.0), bf_knee, bf_hoof, 2.2, shade, hoof);

    // Torso
    c.fill_ellipse_rot(cx, body_y, 16.8, 9.6, body_tilt, INK, 1.0);
    c.fill_ellipse_rot(cx, body_y, 15.4, 8.3, body_tilt, shade, 1.0);
    c.fill_ellipse_rot(cx - 0.4, body_y - 1.2, 14.2, 6.8, body_tilt, coat, 1.0);

    // Front-side legs (brighter coat)
    let (fh_knee, fh_hoof, ff_knee, ff_hoof) = if dragged {
        let k = -(p.anim_time * 14.0).sin() * 5.0;
        ((cx - 8.0, body_y + 11.5), (cx - 9.0 + k, body_y + 21.5),
         (cx + 11.0, body_y + 11.5), (cx + 12.0 - k, body_y + 21.5))
    } else {
        let high = if climbing { 1.85 } else { 1.0 };
        let lift_h = step.max(0.0) * 3.5 * high;
        let lift_f = (-step).max(0.0) * 4.0 * high;
        ((cx - 8.5 + step * 4.2, body_y + 11.2 - lift_h * 0.65), (cx - 9.5 + step * 7.5, FOOT_Y - 1.8 - lift_h),
         (cx + 10.5 - step * 4.5, body_y + 10.8 - lift_f * 0.72), (cx + 11.5 - step * 7.8, FOOT_Y - 1.8 - lift_f))
    };
    leg(&mut c, (cx - 8.5, body_y + 3.5), fh_knee, fh_hoof, 2.35, coat, hoof);
    leg(&mut c, (cx + 10.5, body_y + 3.5), ff_knee, ff_hoof, 2.35, coat, hoof);

    // Neck + flowing mane
    let neck_base = (cx + 11.5, body_y - 3.0);
    let neck_top = if pecking {
        (cx + 21.5, body_y + 4.5)
    } else {
        (cx + 17.5, body_y - 16.5 + if singing { -2.5 } else { 0.0 })
    };
    // Mane along back of neck
    c.fill_capsule(neck_base.0 - 4.0, neck_base.1 - 1.5, neck_top.0 - 4.2, neck_top.1 - 1.0, 3.6, INK, 1.0);
    c.fill_capsule(neck_base.0 - 3.8, neck_base.1 - 1.5, neck_top.0 - 4.0, neck_top.1 - 1.0, 2.5, mane, 1.0);
    // Neck body
    c.fill_capsule(neck_base.0, neck_base.1, neck_top.0, neck_top.1, 6.2, INK, 1.0);
    c.fill_capsule(neck_base.0, neck_base.1, neck_top.0, neck_top.1, 4.9, coat, 1.0);

    let head_tilt = if pecking { 0.65 } else if singing { -0.25 } else if climbing { -0.10 } else { 0.14 };
    draw_head(&mut c, neck_top.0 + 3.5, neck_top.1 - 1.0, head_tilt, p.blink, coat, shade, mane, muzzle);
}

#[allow(clippy::too_many_arguments)]
fn draw_head(
    c: &mut Canvas<'_>,
    hx: f32,
    hy: f32,
    tilt: f32,
    blinking: bool,
    coat: [u8; 3],
    shade: [u8; 3],
    mane: [u8; 3],
    muzzle: [u8; 3],
) {
    let (sin_t, cos_t) = tilt.sin_cos();
    let pt = |lx: f32, ly: f32| (hx + lx * cos_t - ly * sin_t, hy + lx * sin_t + ly * cos_t);

    // Perky horse ears
    let e0 = pt(-3.5, -6.0);
    let e1 = pt(-1.0, -12.8);
    let e2 = pt(1.5, -5.5);
    c.fill_triangle(e0, e1, e2, INK, 1.0);
    let ei0 = pt(-2.6, -6.5);
    let ei1 = pt(-1.0, -11.0);
    let ei2 = pt(0.6, -6.0);
    c.fill_triangle(ei0, ei1, ei2, coat, 1.0);

    // Forelock tuft
    let fl = pt(0.5, -6.2);
    c.fill_ellipse_rot(fl.0, fl.1, 3.2, 2.0, tilt - 0.3, mane, 1.0);

    // Head cranium + elongated muzzle
    let nose = pt(8.5, 2.2);
    c.fill_capsule(hx - 1.5, hy - 0.5, nose.0, nose.1, 5.6, INK, 1.0);
    c.fill_capsule(hx - 1.5, hy - 0.5, nose.0, nose.1, 4.4, coat, 1.0);
    // Soft muzzle tip
    let tip = pt(9.8, 2.8);
    c.fill_ellipse_rot(tip.0, tip.1, 3.8, 3.5, tilt, muzzle, 1.0);
    // White facial blaze stripe
    let b0 = pt(1.2, -3.2);
    let b1 = pt(7.2, -0.4);
    c.fill_capsule(b0.0, b0.1, b1.0, b1.1, 1.15, [252, 250, 245], 0.85);
    // Nostril
    let ns = pt(10.5, 2.0);
    c.fill_circle(ns.0, ns.1, 0.9, INK, 0.9);
    // Cheek shadow
    let ck = pt(-2.2, 1.8);
    c.fill_circle(ck.0, ck.1, 3.0, shade, 0.45);

    // Eye
    let eye = pt(1.8, -1.2);
    if blinking {
        c.fill_capsule(eye.0 - 1.5, eye.1, eye.0 + 1.5, eye.1, 0.65, INK, 1.0);
    } else {
        c.fill_circle(eye.0, eye.1, 1.75, INK, 1.0);
        c.fill_circle(eye.0 + 0.5, eye.1 - 0.55, 0.6, [255, 255, 255], 1.0);
    }
}
