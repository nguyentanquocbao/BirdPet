use super::{BirdPose, Canvas, RenderParams, CANVAS_SIZE, FOOT_Y};

const INK: [u8; 3] = [34, 32, 42];
const BONE: [u8; 3] = [238, 234, 222];
const BONE_SHADE: [u8; 3] = [194, 188, 174];
const BONE_LIGHT: [u8; 3] = [252, 250, 244];
const SOCKET: [u8; 3] = [30, 28, 38];

fn bone_limb(c: &mut Canvas<'_>, a: (f32, f32), b: (f32, f32), r: f32, bone: [u8; 3], shade: [u8; 3]) {
    c.fill_capsule(a.0, a.1, b.0, b.1, r + 1.15, INK, 1.0);
    c.fill_capsule(a.0, a.1, b.0, b.1, r, shade, 1.0);
    c.fill_capsule(a.0 - 0.35, a.1 - 0.35, b.0 - 0.35, b.1 - 0.35, r * 0.65, bone, 1.0);
    c.fill_circle(a.0, a.1, r * 1.15, bone, 1.0);
    c.fill_circle(b.0, b.1, r * 1.15, bone, 1.0);
}

pub fn draw(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 5;
    let (bone, shade) = match variant {
        4 => ([220, 224, 206], [170, 178, 156]), // Ancient mossy tomb skeleton
        3 => ([228, 230, 240], [180, 184, 202]), // Mage skeleton (pale cool bone)
        _ => (BONE, BONE_SHADE),
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let climbing = p.pose == BirdPose::Climbing;
    let digging = p.pose == BirdPose::Foraging;
    let walking = matches!(p.pose, BirdPose::Walking);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let singing = matches!(p.pose, BirdPose::Singing | BirdPose::WingStretch);
    let pecking = matches!(p.pose, BirdPose::Pecking);

    if digging {
        draw_digging(buf, p, variant, bone, shade);
        return;
    }

    let step = if walking || climbing { p.walk_phase.sin() } else { 0.0 };
    let bob = if climbing {
        (p.walk_phase * 2.0).sin() * 1.4
    } else if walking {
        -p.walk_phase.sin().abs() * 2.4
    } else if singing {
        -(p.anim_time * 9.0).sin().abs() * 2.6
    } else if dragged {
        (p.anim_time * 14.0).sin() * 1.5
    } else {
        (p.anim_time * 2.2).sin() * 0.7
    };

    // Soft ground shadow when standing/walking/sleeping.
    if !dragged && !climbing {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, if sleeping { 15.0 } else { 11.5 }, 2.6, 0.0, [20, 22, 30], 0.30);
    }

    if sleeping {
        // Curled up resting skeleton: ribcage on ground, skull resting peacefully.
        let gy = FOOT_Y - 4.0;
        // Legs tucked to the left
        bone_limb(&mut c, (35.0, gy - 2.0), (26.0, gy - 4.5), 1.8, bone, shade);
        bone_limb(&mut c, (26.0, gy - 4.5), (30.0, gy + 1.0), 1.7, bone, shade);
        // Pelvis & spine curled
        c.fill_ellipse_rot(38.0, gy - 2.0, 5.2, 3.6, 0.1, INK, 1.0);
        c.fill_ellipse_rot(38.0, gy - 2.0, 4.0, 2.5, 0.1, bone, 1.0);
        c.fill_ellipse_rot(44.0, gy - 5.0, 7.2, 5.2, -0.25, INK, 1.0);
        c.fill_ellipse_rot(44.0, gy - 5.0, 5.9, 4.0, -0.25, shade, 1.0);
        for i in 0..3 {
            let rx = 40.5 + i as f32 * 3.0;
            c.fill_capsule(rx, gy - 7.5, rx + 0.8, gy - 2.5, 1.1, bone, 1.0);
        }
        // Skull resting on the right
        draw_skull(&mut c, 53.5, gy - 6.0, 0.18, true, false, variant, bone, shade, p.anim_time);
        return;
    }

    let cx = 44.0;
    let hip_y = FOOT_Y - 19.5 + bob;
    let torso_lean = if pecking { 4.5 } else if walking { 1.4 } else { 0.0 };
    let shoulder_x = cx + torso_lean;
    let shoulder_y = hip_y - 16.5;

    // Back leg
    let (back_knee, back_foot) = if dragged {
        let kick = (p.anim_time * 16.0).sin() * 5.0;
        ((cx - 3.5, hip_y + 8.5), (cx - 5.0 + kick, hip_y + 18.0))
    } else if climbing {
        let reach = -step * 5.5;
        ((cx + 3.0, hip_y + 6.0 + reach * 0.6), (cx + 10.5, hip_y + 13.0 + reach))
    } else {
        let s = -step;
        let lift = (-step).max(0.0) * 3.2;
        ((cx - 2.2 + s * 4.5, hip_y + 9.5 - lift * 0.5), (cx - 2.5 + s * 7.8, FOOT_Y - 1.5 - lift))
    };
    bone_limb(&mut c, (cx - 2.0, hip_y + 1.0), back_knee, 1.8, shade, shade);
    bone_limb(&mut c, back_knee, back_foot, 1.65, shade, shade);
    c.fill_capsule(back_foot.0 - 1.0, back_foot.1, back_foot.0 + 4.2, back_foot.1 + 0.4, 1.5, INK, 1.0);
    c.fill_capsule(back_foot.0 - 0.8, back_foot.1, back_foot.0 + 3.8, back_foot.1 + 0.4, 0.95, shade, 1.0);

    // Back arm
    let (back_elbow, back_hand) = if climbing {
        let reach = step * 7.0;
        ((shoulder_x + 4.5, shoulder_y - 3.5 + reach * 0.5), (shoulder_x + 12.0, shoulder_y - 11.0 + reach))
    } else {
        let back_arm_swing = if dragged {
            -10.0
        } else if singing {
            -11.0 + (p.anim_time * 10.0).sin() * 3.5
        } else {
            step * 6.5
        };
        (
            (shoulder_x - 3.0 + back_arm_swing * 0.5, shoulder_y + 6.5 + if dragged || singing { -6.0 } else { 0.0 }),
            (shoulder_x - 2.0 + back_arm_swing, shoulder_y + 13.0 + if dragged || singing { -13.0 } else { 0.0 }),
        )
    };
    bone_limb(&mut c, (shoulder_x - 2.5, shoulder_y + 1.0), back_elbow, 1.5, shade, shade);
    bone_limb(&mut c, back_elbow, back_hand, 1.35, shade, shade);

    // Optional tattered mage cloak behind torso
    if variant == 3 {
        let sway = (p.anim_time * 3.5 + p.walk_phase).sin() * 2.2;
        c.fill_capsule(shoulder_x - 3.5, shoulder_y + 1.0, cx - 8.5 + sway, hip_y + 7.0, 5.5, INK, 1.0);
        c.fill_capsule(shoulder_x - 3.0, shoulder_y + 1.5, cx - 7.8 + sway, hip_y + 6.0, 4.3, [76, 54, 118], 1.0);
    }

    // Pelvis
    c.fill_ellipse_rot(cx, hip_y, 6.2, 3.8, 0.0, INK, 1.0);
    c.fill_ellipse_rot(cx, hip_y, 4.9, 2.7, 0.0, shade, 1.0);
    c.fill_ellipse_rot(cx + 0.4, hip_y - 0.4, 3.6, 1.8, 0.0, bone, 1.0);

    // Spine + Ribcage
    c.fill_capsule(cx, hip_y - 1.5, shoulder_x, shoulder_y, 2.5, INK, 1.0);
    c.fill_capsule(cx, hip_y - 1.5, shoulder_x, shoulder_y, 1.45, bone, 1.0);
    for i in 0..3 {
        let t = 0.25 + i as f32 * 0.28;
        let rx = cx + (shoulder_x - cx) * t;
        let ry = hip_y - 3.0 + (shoulder_y - (hip_y - 3.0)) * t;
        let rw = 6.8 - (i as f32 - 1.0).abs() * 1.1;
        c.fill_ellipse_rot(rx + 0.6, ry, rw + 1.0, 2.5, 0.08, INK, 1.0);
        c.fill_ellipse_rot(rx + 0.6, ry, rw, 1.55, 0.08, shade, 1.0);
        c.fill_ellipse_rot(rx + 0.8, ry - 0.35, rw * 0.82, 0.95, 0.08, bone, 1.0);
        // Dark intercostal gap center
        c.fill_ellipse_rot(rx + 0.9, ry + 0.4, rw * 0.45, 0.6, 0.08, SOCKET, 0.65);
    }
    // Collarbone
    c.fill_capsule(shoulder_x - 5.5, shoulder_y + 0.5, shoulder_x + 5.5, shoulder_y + 0.5, 2.0, INK, 1.0);
    c.fill_capsule(shoulder_x - 5.0, shoulder_y + 0.5, shoulder_x + 5.0, shoulder_y + 0.5, 1.1, bone, 1.0);

    // Front leg
    let (front_knee, front_foot) = if dragged {
        let kick = -(p.anim_time * 16.0).sin() * 5.0;
        ((cx + 3.5, hip_y + 8.5), (cx + 5.0 + kick, hip_y + 18.0))
    } else if climbing {
        let reach = step * 5.5;
        ((cx + 5.0, hip_y + 6.0 + reach * 0.6), (cx + 12.5, hip_y + 13.0 + reach))
    } else {
        let s = step;
        let lift = step.max(0.0) * 3.2;
        ((cx + 2.2 + s * 4.5, hip_y + 9.5 - lift * 0.5), (cx + 2.5 + s * 7.8, FOOT_Y - 1.5 - lift))
    };
    bone_limb(&mut c, (cx + 2.0, hip_y + 1.0), front_knee, 1.9, bone, shade);
    bone_limb(&mut c, front_knee, front_foot, 1.75, bone, shade);
    c.fill_capsule(front_foot.0 - 1.0, front_foot.1, front_foot.0 + 4.5, front_foot.1 + 0.4, 1.6, INK, 1.0);
    c.fill_capsule(front_foot.0 - 0.8, front_foot.1, front_foot.0 + 4.0, front_foot.1 + 0.4, 1.0, bone, 1.0);

    // Neck + Skull
    let head_x = shoulder_x + if pecking { 4.2 } else { 1.0 };
    let head_y = shoulder_y - 11.5 + if pecking { 4.0 } else { 0.0 };
    c.fill_capsule(shoulder_x, shoulder_y - 1.0, head_x - 0.5, head_y + 7.5, 2.2, INK, 1.0);
    c.fill_capsule(shoulder_x, shoulder_y - 1.0, head_x - 0.5, head_y + 7.5, 1.2, bone, 1.0);

    let head_tilt = if pecking {
        0.34
    } else if singing {
        -0.18 + (p.anim_time * 8.0).sin() * 0.08
    } else if walking {
        step * 0.06
    } else {
        0.0
    };
    draw_skull(&mut c, head_x, head_y, head_tilt, p.blink, singing || dragged, variant, bone, shade, p.anim_time);

    // Front arm
    let (front_elbow, front_hand) = if climbing {
        let reach = -step * 7.0;
        ((shoulder_x + 6.0, shoulder_y - 3.0 + reach * 0.5), (shoulder_x + 13.5, shoulder_y - 10.5 + reach))
    } else {
        let front_arm_swing = if dragged {
            9.0
        } else if singing {
            10.5 - (p.anim_time * 10.0).sin() * 3.5
        } else if pecking {
            7.0
        } else {
            -step * 6.5
        };
        (
            (shoulder_x + 3.2 + front_arm_swing * 0.45, shoulder_y + 6.2 + if dragged || singing { -6.5 } else { 0.0 }),
            (shoulder_x + 4.2 + front_arm_swing, shoulder_y + 12.6 + if dragged || singing { -13.5 } else { 0.0 }),
        )
    };
    bone_limb(&mut c, (shoulder_x + 2.8, shoulder_y + 1.0), front_elbow, 1.6, bone, shade);
    bone_limb(&mut c, front_elbow, front_hand, 1.45, bone, shade);

    // Knight sword or Mage staff in front hand for extra character!
    if variant == 2 {
        c.fill_capsule(front_hand.0, front_hand.1, front_hand.0 + 7.5, front_hand.1 - 7.5, 1.35, INK, 1.0);
        c.fill_capsule(front_hand.0 + 0.5, front_hand.1 - 0.5, front_hand.0 + 7.2, front_hand.1 - 7.2, 0.75, [186, 198, 212], 1.0);
        c.fill_capsule(front_hand.0 - 1.5, front_hand.1 - 2.2, front_hand.0 + 2.2, front_hand.1 + 1.5, 0.9, [156, 114, 62], 1.0);
    } else if variant == 3 {
        let tip = (front_hand.0 + 5.5, front_hand.1 - 11.0);
        c.fill_capsule(front_hand.0 - 2.0, front_hand.1 + 6.0, tip.0, tip.1, 1.25, [76, 56, 46], 1.0);
        let glow = 0.65 + 0.35 * (p.anim_time * 5.0).sin();
        c.fill_circle(tip.0, tip.1, 3.6, [98, 214, 245], 0.32 * glow);
        c.fill_circle(tip.0, tip.1, 1.9, [178, 246, 255], 0.95);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_skull(
    c: &mut Canvas<'_>,
    hx: f32,
    hy: f32,
    tilt: f32,
    blinking: bool,
    jaw_open: bool,
    variant: usize,
    bone: [u8; 3],
    shade: [u8; 3],
    time: f32,
) {
    // Cranium outline + fill
    c.fill_ellipse_rot(hx, hy - 1.2, 10.6, 9.6, tilt, INK, 1.0);
    c.fill_ellipse_rot(hx, hy - 1.2, 9.3, 8.3, tilt, shade, 1.0);
    c.fill_ellipse_rot(hx - 0.6, hy - 2.0, 8.3, 7.2, tilt, bone, 1.0);
    c.fill_ellipse_rot(hx - 2.6, hy - 5.2, 3.4, 2.0, tilt - 0.3, BONE_LIGHT, 0.75);

    // Jaw / teeth block
    let jaw_dy = if jaw_open { 2.0 } else { 0.0 };
    c.fill_ellipse_rot(hx + 2.2, hy + 6.8 + jaw_dy, 6.4, 3.6, tilt, INK, 1.0);
    c.fill_ellipse_rot(hx + 2.2, hy + 6.5 + jaw_dy, 5.2, 2.6, tilt, bone, 1.0);
    // Tooth grooves
    for t in 0..3 {
        let tx = hx + 0.0 + t as f32 * 2.2;
        c.fill_capsule(tx, hy + 5.2 + jaw_dy, tx, hy + 7.7 + jaw_dy, 0.45, INK, 0.9);
    }

    // Hollow eye sockets (facing right)
    let e_l = (hx + 0.2, hy - 0.3);
    let e_r = (hx + 5.4, hy - 0.1);
    if blinking {
        c.fill_capsule(e_l.0 - 2.0, e_l.1, e_l.0 + 2.0, e_l.1, 0.75, SOCKET, 1.0);
        c.fill_capsule(e_r.0 - 1.6, e_r.1, e_r.0 + 1.6, e_r.1, 0.75, SOCKET, 1.0);
    } else {
        c.fill_ellipse_rot(e_l.0, e_l.1, 2.7, 2.9, -0.08, SOCKET, 1.0);
        c.fill_ellipse_rot(e_r.0, e_r.1, 2.2, 2.7, 0.08, SOCKET, 1.0);
        // Subtle eerie eye glow for Mage (cyan) and Ancient Mossy (pale green)
        if variant == 3 || variant == 4 {
            let pulse = 0.6 + 0.4 * (time * 4.2).sin();
            let glow = if variant == 3 { [112, 234, 255] } else { [152, 245, 132] };
            c.fill_circle(e_l.0 + 0.3, e_l.1, 1.15, glow, pulse);
            c.fill_circle(e_r.0 + 0.2, e_r.1, 1.0, glow, pulse);
        } else {
            // Tiny glint so classic skeleton reads expressive
            c.fill_circle(e_l.0 + 0.7, e_l.1 - 0.7, 0.65, BONE_LIGHT, 0.55);
            c.fill_circle(e_r.0 + 0.5, e_r.1 - 0.7, 0.55, BONE_LIGHT, 0.55);
        }
    }

    // Nasal cavity
    c.fill_ellipse_rot(hx + 3.4, hy + 2.8, 1.05, 1.35, 0.0, SOCKET, 0.95);

    // Variant headgear / details
    match variant {
        1 => {
            // Pirate red bandana + eyepatch strap
            c.fill_ellipse_rot(hx - 0.5, hy - 6.8, 9.6, 3.2, tilt - 0.12, INK, 1.0);
            c.fill_ellipse_rot(hx - 0.5, hy - 6.8, 8.6, 2.3, tilt - 0.12, [196, 48, 54], 1.0);
            c.fill_capsule(hx - 8.5, hy - 6.0, hx - 12.2, hy - 3.5, 1.5, [168, 36, 42], 1.0);
            c.fill_capsule(hx - 8.5, hy - 5.0, hx - 11.4, hy - 1.2, 1.3, [196, 48, 54], 1.0);
        }
        2 => {
            // Knight rusty iron helm
            c.fill_ellipse_rot(hx - 0.4, hy - 6.6, 10.6, 5.0, tilt - 0.08, INK, 1.0);
            c.fill_ellipse_rot(hx - 0.4, hy - 6.6, 9.4, 4.0, tilt - 0.08, [122, 130, 144], 1.0);
            c.fill_ellipse_rot(hx - 2.0, hy - 8.2, 5.2, 1.8, tilt - 0.15, [176, 186, 200], 0.8);
            c.fill_capsule(hx + 1.5, hy - 10.8, hx + 4.0, hy - 7.5, 1.5, [196, 62, 58], 1.0);
        }
        3 => {
            // Mage purple hood
            c.fill_ellipse_rot(hx - 1.8, hy - 4.8, 11.0, 6.8, tilt - 0.18, INK, 1.0);
            c.fill_ellipse_rot(hx - 1.8, hy - 4.8, 9.6, 5.6, tilt - 0.18, [86, 60, 134], 1.0);
            c.fill_ellipse_rot(hx - 0.8, hy - 6.8, 6.2, 2.4, tilt - 0.12, [122, 88, 176], 0.7);
        }
        4 => {
            // Ancient tomb moss patch on skull
            c.fill_ellipse_rot(hx - 3.8, hy - 7.2, 4.2, 2.2, -0.35, [48, 102, 54], 0.95);
            c.fill_ellipse_rot(hx - 2.4, hy - 8.2, 2.8, 1.6, -0.2, [96, 158, 72], 0.92);
        }
        _ => {
            // Classic tiny skull crack
            c.fill_capsule(hx - 2.5, hy - 7.8, hx - 0.5, hy - 5.2, 0.42, INK, 0.75);
            c.fill_capsule(hx - 0.5, hy - 5.2, hx - 1.6, hy - 3.6, 0.38, INK, 0.7);
        }
    }
}

fn smoothstep(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn draw_digging(buf: &mut [u8], p: &RenderParams, variant: usize, bone: [u8; 3], shade: [u8; 3]) {
    let t = p.action_time.clamp(0.0, 1.0);
    // 4 phases:
    // 0.00..0.34: lean down & dig rapidly with both hands, opening dark grave hole & tossing dirt clods
    // 0.34..0.56: sink down into the grave hole
    // 0.56..0.76: hidden inside, then peek top of skull out
    // 0.76..1.00: pop back out and close hole
    let hole_open = if t < 0.34 {
        smoothstep(t / 0.34)
    } else if t < 0.84 {
        1.0
    } else {
        1.0 - smoothstep((t - 0.84) / 0.16)
    };

    let sink = if t < 0.34 {
        0.0
    } else if t < 0.56 {
        smoothstep((t - 0.34) / 0.22) * 52.0
    } else if t < 0.65 {
        52.0
    } else if t < 0.76 {
        // Peek skull & eyes out of the hole
        52.0 - smoothstep((t - 0.65) / 0.11) * 14.5
    } else {
        let u = smoothstep((t - 0.76) / 0.24);
        37.5 * (1.0 - u)
    };

    let is_digging_hands = t < 0.34;
    let dig_cyc = t * 28.0;
    let cx = 44.0;
    let hole_rx = 3.0 + hole_open * 13.5;
    let hole_ry = 1.2 + hole_open * 3.4;

    // 1. Draw back soil mound & dark grave pit onto buf
    {
        let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
        let dirt_dark = [58, 44, 34];
        let dirt_mid = [86, 66, 48];
        // Soil rim behind pit
        if hole_open > 0.05 {
            c.fill_ellipse_rot(cx, FOOT_Y - 0.4, hole_rx + 3.2, hole_ry + 2.0, 0.0, dirt_dark, 0.96);
            c.fill_ellipse_rot(cx - 5.0 * hole_open, FOOT_Y - 1.6, hole_rx * 0.62, hole_ry * 0.9, -0.1, dirt_mid, 0.92);
            c.fill_ellipse_rot(cx + 5.5 * hole_open, FOOT_Y - 1.3, hole_rx * 0.52, hole_ry * 0.85, 0.12, dirt_mid, 0.90);
            // Dark pit interior
            c.fill_ellipse_rot(cx, FOOT_Y + 0.5, hole_rx, hole_ry, 0.0, [16, 14, 20], 0.98);
        }
    }

    // 2. Render skeleton shifted downward by `sink` into a temp buffer, then clip below FOOT_Y + 0.8
    let mut temp = vec![0u8; buf.len()];
    {
        let mut c = Canvas::new(&mut temp, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
        let lean = if is_digging_hands { 5.8 + (dig_cyc * 2.0).sin() * 1.4 } else { 0.8 };
        let crouch = if is_digging_hands { 5.5 + (dig_cyc * 2.0).sin().abs() * 1.6 } else { 0.0 };
        let hip_y = FOOT_Y - 19.5 + crouch + sink;
        let shoulder_x = cx + lean;
        let shoulder_y = hip_y - 16.0 + if is_digging_hands { 2.5 } else { 0.0 };

        // Legs (planted wide while digging, straight while sinking)
        let foot_y = FOOT_Y - 1.5 + sink;
        bone_limb(&mut c, (cx - 2.0, hip_y + 1.0), (cx - 5.5, hip_y + 9.0), 1.8, shade, shade);
        bone_limb(&mut c, (cx - 5.5, hip_y + 9.0), (cx - 6.0, foot_y), 1.65, shade, shade);
        bone_limb(&mut c, (cx + 2.0, hip_y + 1.0), (cx + 5.0, hip_y + 9.0), 1.9, bone, shade);
        bone_limb(&mut c, (cx + 5.0, hip_y + 9.0), (cx + 5.5, foot_y), 1.75, bone, shade);

        // Back arm (scooping downward when digging, raised up when sinking/popping)
        let (be, bh) = if is_digging_hands {
            let s = dig_cyc.sin();
            ((shoulder_x + 3.0 + s * 2.0, shoulder_y + 9.5), (cx + 2.5 + s * 6.5, FOOT_Y - 1.5 + (s.abs() * -3.5)))
        } else {
            let raise = (sink / 28.0).clamp(0.0, 1.0);
            (
                (shoulder_x - 4.5, shoulder_y + 5.0 - raise * 8.5),
                (shoulder_x - 6.5, shoulder_y + 11.0 - raise * 16.0),
            )
        };
        bone_limb(&mut c, (shoulder_x - 2.5, shoulder_y + 1.0), be, 1.5, shade, shade);
        bone_limb(&mut c, be, bh, 1.35, shade, shade);

        // Pelvis & spine & ribcage
        c.fill_ellipse_rot(cx, hip_y, 6.2, 3.8, 0.0, INK, 1.0);
        c.fill_ellipse_rot(cx, hip_y, 4.9, 2.7, 0.0, bone, 1.0);
        c.fill_capsule(cx, hip_y - 1.5, shoulder_x, shoulder_y, 2.5, INK, 1.0);
        c.fill_capsule(cx, hip_y - 1.5, shoulder_x, shoulder_y, 1.45, bone, 1.0);
        for i in 0..3 {
            let frac = 0.25 + i as f32 * 0.28;
            let rx = cx + (shoulder_x - cx) * frac;
            let ry = hip_y - 3.0 + (shoulder_y - (hip_y - 3.0)) * frac;
            let rw = 6.8 - (i as f32 - 1.0).abs() * 1.1;
            c.fill_ellipse_rot(rx + 0.6, ry, rw + 1.0, 2.5, 0.08, INK, 1.0);
            c.fill_ellipse_rot(rx + 0.6, ry, rw, 1.55, 0.08, shade, 1.0);
            c.fill_ellipse_rot(rx + 0.8, ry - 0.35, rw * 0.82, 0.95, 0.08, bone, 1.0);
        }

        // Skull
        let head_x = shoulder_x + if is_digging_hands { 3.2 } else { 0.8 };
        let head_y = shoulder_y - 11.0 + if is_digging_hands { 3.5 } else { 0.0 };
        c.fill_capsule(shoulder_x, shoulder_y - 1.0, head_x - 0.5, head_y + 7.5, 2.2, INK, 1.0);
        c.fill_capsule(shoulder_x, shoulder_y - 1.0, head_x - 0.5, head_y + 7.5, 1.2, bone, 1.0);
        let head_tilt = if is_digging_hands {
            0.38
        } else if (0.65..0.76).contains(&t) {
            ((t - 0.65) * 28.0).sin() * 0.14
        } else {
            -0.06
        };
        draw_skull(&mut c, head_x, head_y, head_tilt, p.blink, t > 0.78 && t < 0.92, variant, bone, shade, p.anim_time);

        // Front arm
        let (fe, fh) = if is_digging_hands {
            let s = (dig_cyc + std::f32::consts::PI).sin();
            ((shoulder_x + 4.5 + s * 2.5, shoulder_y + 9.5), (cx + 5.0 + s * 6.5, FOOT_Y - 1.2 + (s.abs() * -3.5)))
        } else {
            let raise = (sink / 28.0).clamp(0.0, 1.0);
            (
                (shoulder_x + 4.5, shoulder_y + 5.0 - raise * 8.5),
                (shoulder_x + 6.5, shoulder_y + 11.0 - raise * 16.0),
            )
        };
        bone_limb(&mut c, (shoulder_x + 2.8, shoulder_y + 1.0), fe, 1.6, bone, shade);
        bone_limb(&mut c, fe, fh, 1.45, bone, shade);
    }

    // Composite temp onto buf, clipping everything below the front lip of the grave hole
    let w = CANVAS_SIZE as usize;
    let h = CANVAS_SIZE as usize;
    for y in 0..h {
        if (y as f32) > FOOT_Y + 1.2 {
            continue;
        }
        for x in 0..w {
            let i = (y * w + x) * 4;
            let sa = temp[i + 3] as f32 / 255.0;
            if sa <= 0.0 { continue; }
            let inv = 1.0 - sa;
            for ch in 0..4 {
                buf[i + ch] = (temp[i + ch] as f32 + buf[i + ch] as f32 * inv).clamp(0.0, 255.0) as u8;
            }
        }
    }

    // 3. Draw front dirt lip & flying soil clods on top
    {
        let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
        let dirt_dark = [54, 40, 30];
        let dirt_hi = [104, 80, 58];
        if hole_open > 0.05 {
            // Front lip arc right along FOOT_Y + 2.0
            c.fill_capsule(
                cx - hole_rx * 0.92,
                FOOT_Y + 2.4,
                cx + hole_rx * 0.92,
                FOOT_Y + 2.4,
                1.9,
                dirt_dark,
                0.96,
            );
            c.fill_capsule(
                cx - hole_rx * 0.72,
                FOOT_Y + 1.7,
                cx + hole_rx * 0.72,
                FOOT_Y + 1.7,
                1.0,
                dirt_hi,
                0.85,
            );
        }
        // Flying dirt clods while digging or popping back up
        if is_digging_hands || (t > 0.76 && t < 0.94) {
            let phase = if is_digging_hands { t * 14.0 } else { (t - 0.76) * 18.0 };
            for k in 0..4 {
                let u = (phase + k as f32 * 0.27).fract();
                let dir = if k % 2 == 0 { -1.0 } else { 1.0 };
                let clod_x = cx + dir * (4.0 + u * 16.0);
                let clod_y = FOOT_Y - 1.0 - (u * std::f32::consts::PI).sin() * (11.0 + (k as f32) * 2.5);
                let r = (1.9 - u * 0.9).max(0.7);
                c.fill_circle(clod_x, clod_y, r + 0.5, INK, (1.0 - u) * 0.9);
                c.fill_circle(clod_x, clod_y, r, if k % 2 == 0 { dirt_hi } else { dirt_dark }, (1.0 - u) * 0.95);
            }
        }
    }
}
