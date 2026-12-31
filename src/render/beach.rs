use super::{BirdPose, Canvas, RenderParams, CANVAS_SIZE, FOOT_Y};
use std::f32::consts::TAU;

const INK: [u8; 3] = [38, 32, 34];

fn limb(c: &mut Canvas<'_>, a: (f32, f32), b: (f32, f32), r: f32, col: [u8; 3], shade: [u8; 3]) {
    c.fill_capsule(a.0, a.1, b.0, b.1, r + 1.05, INK, 1.0);
    c.fill_capsule(a.0, a.1, b.0, b.1, r, shade, 1.0);
    c.fill_capsule(a.0 - 0.3, a.1 - 0.3, b.0 - 0.3, b.1 - 0.3, r * 0.66, col, 1.0);
}

fn draw_tropical_swim_ripples(c: &mut Canvas<'_>, cx: f32, y: f32, half_w: f32, anim_time: f32) {
    let shift = (anim_time * 7.5).sin() * 2.4;
    c.fill_capsule(cx - half_w, y + 1.2, cx + half_w, y + 1.2, 3.0, [32, 158, 198], 0.88);
    c.fill_capsule(cx - half_w + 1.5 + shift, y - 0.4, cx + half_w - 1.5 + shift, y - 0.4, 1.8, [168, 240, 252], 0.88);
    c.fill_capsule(cx - half_w * 0.68 - shift, y + 0.8, cx + half_w * 0.68 - shift, y + 0.8, 1.3, [244, 254, 255], 0.95);
    let splash = (anim_time * 11.0).sin().abs();
    c.fill_circle(cx - half_w - 2.2, y - 2.0 - splash * 3.4, 1.4, [232, 252, 255], 0.84);
}

/// Cua biển (Beach Crab) — cheerful golden-beach crab with snapping claws & eye stalks!
pub fn draw_crab(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (shell, shade, belly) = match variant {
        1 => ([246, 134, 48], [194, 86, 26], [255, 224, 158]),  // Sunset orange crab
        2 => ([64, 188, 198], [38, 132, 146], [218, 248, 250]), // Tropical turquoise crab
        _ => ([232, 68, 56], [176, 38, 34], [255, 202, 168]),   // Classic coral red crab
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking { p.walk_phase.sin() } else { 0.0 };

    if !dragged && !p.swimming_in_sea {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, 18.5, 2.7, 0.0, [86, 62, 34], 0.28);
    }

    let cx = 44.0;
    let cy = FOOT_Y - 12.5 + if p.swimming_in_sea { 5.2 + (p.anim_time * 4.2).sin() * 1.4 } else if sleeping { 3.5 } else if walking { -step.abs() * 2.2 } else { (p.anim_time * 2.8).sin() * 0.6 };

    // 6 scuttling crab legs (hidden under water when swimming!)
    if !p.swimming_in_sea {
        for side in [-1.0_f32, 1.0] {
            for i in 0..3 {
                let phase = step * if (i % 2 == 0) == (side > 0.0) { 1.0 } else { -1.0 };
                let root = (cx + side * (11.0 + i as f32 * 1.4), cy + 1.5 + i as f32 * 2.0);
                let knee = (cx + side * (19.5 + i as f32 * 2.2), cy - 1.5 + i as f32 * 2.8 - phase * 2.5);
                let foot = (cx + side * (22.0 + i as f32 * 2.0), FOOT_Y - 1.8 - phase.max(0.0) * 3.0);
                limb(&mut c, root, knee, 1.8, shell, shade);
                limb(&mut c, knee, foot, 1.5, shell, shade);
            }
        }
    }

    // Raised snapping claws!
    let snap = if sleeping { 0.0 } else { (p.anim_time * 5.2).sin().abs() * 0.35 };
    for side in [-1.0_f32, 1.0] {
        let arm_end = (cx + side * 16.5, cy - 13.5 + if sleeping { 8.0 } else { -snap * 4.0 });
        limb(&mut c, (cx + side * 10.0, cy - 4.0), arm_end, 2.4, shell, shade);
        // Pincer halves
        c.fill_ellipse_rot(arm_end.0 + side * 2.5, arm_end.1 - 4.5, 6.2, 4.2, side * (-0.4 - snap), INK, 1.0);
        c.fill_ellipse_rot(arm_end.0 + side * 2.5, arm_end.1 - 4.5, 5.0, 3.1, side * (-0.4 - snap), shell, 1.0);
        c.fill_ellipse_rot(arm_end.0 - side * 2.0, arm_end.1 - 3.0, 4.8, 2.8, side * (0.45 + snap), INK, 1.0);
        c.fill_ellipse_rot(arm_end.0 - side * 2.0, arm_end.1 - 3.0, 3.7, 1.9, side * (0.45 + snap), shade, 1.0);
    }

    // Wide rounded crab carapace
    c.fill_ellipse_rot(cx, cy, 16.2, 10.6, 0.0, INK, 1.0);
    c.fill_ellipse_rot(cx, cy, 15.0, 9.4, 0.0, shade, 1.0);
    c.fill_ellipse_rot(cx, cy - 1.5, 13.6, 7.6, 0.0, shell, 1.0);
    c.fill_ellipse_rot(cx, cy + 4.8, 9.2, 3.4, 0.0, belly, 0.92);

    // Tall cute eye stalks!
    for side in [-1.0_f32, 1.0] {
        let ex = cx + side * 6.0;
        let ey = cy - 13.5 + if sleeping { 4.5 } else { 0.0 };
        c.fill_capsule(cx + side * 4.5, cy - 7.5, ex, ey, 1.5, INK, 1.0);
        c.fill_capsule(cx + side * 4.5, cy - 7.5, ex, ey, 0.9, shell, 1.0);
        c.fill_circle(ex, ey, 3.4, INK, 1.0);
        c.fill_circle(ex, ey, 2.4, [252, 252, 255], 1.0);
        if sleeping || p.blink {
            c.fill_capsule(ex - 1.4, ey, ex + 1.4, ey, 0.65, INK, 1.0);
        } else {
            c.fill_circle(ex + 0.5, ey, 1.35, INK, 1.0);
            c.fill_circle(ex + 0.1, ey - 0.6, 0.5, [255, 255, 255], 0.98);
        }
    }
    // Happy little smile
    c.fill_capsule(cx - 3.2, cy + 1.5, cx + 3.2, cy + 1.5, 0.75, INK, 0.9);
    if p.swimming_in_sea {
        draw_tropical_swim_ripples(&mut c, cx, FOOT_Y - 2.5, 20.0, p.anim_time);
    }

    c.draw_effects(cx + 8.0, cy - 18.0, p, INK);
}

/// Rùa biển (Sea Turtle) — friendly beach sea turtle with patterned emerald shell & flippers.
pub fn draw_sea_turtle(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (skin, shell, shell_hi, rim) = match variant {
        1 => ([152, 198, 108], [164, 118, 56], [218, 174, 96], [242, 214, 142]), // Golden sand turtle
        2 => ([92, 196, 186], [38, 118, 128], [76, 172, 182], [176, 232, 228]),  // Lagoon teal turtle
        _ => ([116, 194, 112], [56, 124, 68], [98, 174, 98], [214, 206, 146]),   // Classic green sea turtle
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking { p.walk_phase.sin() } else { 0.0 };

    if !dragged && !p.swimming_in_sea {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, 20.0, 2.8, 0.0, [86, 62, 34], 0.28);
    }

    let cx = 42.0;
    let cy = FOOT_Y - 12.5 + if p.swimming_in_sea { 4.2 + (p.anim_time * 3.8).sin() * 1.6 } else if sleeping { 3.0 } else if walking { -step.abs() * 1.6 } else { 0.0 };

    // Flipper legs crawling across sand or rowing through tropical sea!
    if p.swimming_in_sea {
        let stroke = (p.anim_time * 7.5).sin() * 4.5;
        limb(&mut c, (cx + 8.0, cy + 4.0), (cx + 15.0 + stroke, FOOT_Y - 1.5), 3.6, skin, [74, 134, 72]);
    } else {
        let bf = (cx - 12.0 - step * 4.5, FOOT_Y - 2.2 - (-step).max(0.0) * 2.0);
        let ff = (cx + 10.5 + step * 5.2, FOOT_Y - 2.2 - step.max(0.0) * 2.2);
        limb(&mut c, (cx - 9.0, cy + 5.0), bf, 3.2, skin, [74, 134, 72]);
        limb(&mut c, (cx + 8.0, cy + 5.0), ff, 3.6, skin, [74, 134, 72]);
    }

    // Little tail
    c.fill_triangle((cx - 17.5, cy + 3.0), (cx - 17.5, cy + 7.0), (cx - 24.5, cy + 6.5), INK, 1.0);
    c.fill_triangle((cx - 17.2, cy + 3.7), (cx - 17.2, cy + 6.3), (cx - 22.8, cy + 6.0), skin, 1.0);

    // Domed patterned shell
    c.fill_ellipse_rot(cx, cy - 1.0, 19.0, 12.2, 0.0, INK, 1.0);
    c.fill_ellipse_rot(cx, cy - 1.0, 17.6, 10.8, 0.0, shell, 1.0);
    // Scute patches on shell
    c.fill_ellipse_rot(cx - 7.5, cy - 2.0, 5.2, 4.4, -0.2, shell_hi, 0.88);
    c.fill_ellipse_rot(cx + 0.5, cy - 4.2, 6.0, 4.8, 0.0, shell_hi, 0.90);
    c.fill_ellipse_rot(cx + 8.5, cy - 1.8, 5.0, 4.2, 0.2, shell_hi, 0.88);
    // Light shell rim
    c.fill_capsule(cx - 16.5, cy + 6.2, cx + 16.5, cy + 6.2, 2.4, INK, 1.0);
    c.fill_capsule(cx - 16.0, cy + 6.2, cx + 16.0, cy + 6.2, 1.5, rim, 1.0);

    // Neck & friendly turtle head
    let hx = cx + if sleeping { 17.5 } else { 22.0 };
    let hy = cy + if sleeping { 2.5 } else { -3.5 };
    limb(&mut c, (cx + 13.0, cy + 2.0), (hx - 2.0, hy + 2.0), 4.0, skin, [74, 134, 72]);
    c.fill_ellipse_rot(hx, hy, 8.2, 6.8, 0.08, INK, 1.0);
    c.fill_ellipse_rot(hx, hy, 7.0, 5.6, 0.08, skin, 1.0);
    if sleeping || p.blink {
        c.fill_capsule(hx + 1.0, hy - 1.2, hx + 4.4, hy - 1.2, 0.8, INK, 1.0);
    } else {
        c.fill_circle(hx + 2.8, hy - 1.4, 2.0, INK, 1.0);
        c.fill_circle(hx + 3.4, hy - 2.0, 0.72, [255, 255, 255], 0.98);
    }
    c.fill_capsule(hx + 1.5, hy + 2.8, hx + 6.0, hy + 2.0, 0.7, INK, 0.85);
    if p.swimming_in_sea {
        draw_tropical_swim_ripples(&mut c, cx + 2.0, FOOT_Y - 2.5, 22.0, p.anim_time);
    }

    c.draw_effects(hx + 5.0, hy - 11.0, p, INK);
}

/// Hải âu (Seagull) — coastal white gull with swept grey wings, black wingtips & yellow beak!
pub fn draw_seagull(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let wing_grey = [164, 178, 196];
    let wing_dark = [44, 48, 58];
    let white = [250, 252, 255];
    let shade = [212, 224, 238];

    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged | BirdPose::Falling);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);

    if flying {
        let bob = (p.anim_time * 4.4).sin() * 2.4;
        let flap = (p.flap_phase * 0.9).sin();
        let cx = 45.0;
        let cy = 46.0 + bob;

        // Back wing arching up
        let bw_tip = (cx - 12.0, cy - 22.0 + flap * 10.0);
        c.fill_triangle((cx + 5.0, cy - 2.0), (cx - 4.0, cy - 11.0 + flap * 5.0), bw_tip, INK, 1.0);
        c.fill_triangle((cx + 4.0, cy - 2.2), (cx - 4.0, cy - 10.2 + flap * 5.0), (bw_tip.0 + 1.2, bw_tip.1 + 1.8), wing_grey, 1.0);
        c.fill_capsule(bw_tip.0, bw_tip.1, bw_tip.0 - 4.5, bw_tip.1 + 2.5, 1.7, wing_dark, 1.0);

        // White tail fan
        c.fill_triangle((cx - 13.0, cy + 1.0), (cx - 28.0, cy - 1.5), (cx - 26.5, cy + 7.5), INK, 1.0);
        c.fill_triangle((cx - 13.5, cy + 1.2), (cx - 26.2, cy - 0.5), (cx - 25.0, cy + 6.2), white, 1.0);

        // Sleek aerodynamic white gull body
        c.fill_ellipse_rot(cx, cy + 1.0, 16.0, 7.6, -0.08, INK, 1.0);
        c.fill_ellipse_rot(cx, cy + 1.0, 14.8, 6.4, -0.08, shade, 1.0);
        c.fill_ellipse_rot(cx + 0.8, cy - 0.4, 13.5, 5.0, -0.08, white, 1.0);

        // Front swept gull wing with black tips!
        let fw_tip = (cx - 18.0 + flap * 2.5, cy - 10.0 + flap * 21.0);
        let fw_elbow = (cx + 2.0, cy - 3.0 + flap * 9.0);
        c.fill_triangle((cx + 6.5, cy - 0.5), fw_elbow, fw_tip, INK, 1.0);
        c.fill_triangle((cx - 7.5, cy + 1.5), (cx + 6.5, cy - 0.5), fw_tip, INK, 1.0);
        c.fill_triangle((cx + 5.6, cy - 0.5), (fw_elbow.0, fw_elbow.1 + 1.2), (fw_tip.0 + 1.8, fw_tip.1 + 1.4), wing_grey, 1.0);
        c.fill_triangle((cx - 6.6, cy + 1.0), (cx + 5.6, cy - 0.5), (fw_tip.0 + 1.8, fw_tip.1 + 1.4), wing_grey, 1.0);
        // Iconic black wingtip primaries
        c.fill_capsule(fw_tip.0 + 2.0, fw_tip.1 + 1.0, fw_tip.0 - 5.5, fw_tip.1 + 2.5, 2.0, wing_dark, 1.0);
        c.fill_capsule(fw_tip.0 + 4.0, fw_tip.1 + 3.2, fw_tip.0 - 2.5, fw_tip.1 + 4.8, 1.6, wing_dark, 1.0);

        // Head & yellow beak with red spot
        let hx = cx + 16.5;
        let hy = cy - 4.0;
        c.fill_circle(hx, hy, 7.6, INK, 1.0);
        c.fill_circle(hx, hy, 6.5, white, 1.0);
        c.fill_triangle((hx + 5.0, hy - 2.2), (hx + 5.0, hy + 2.4), (hx + 14.5, hy + 0.6), INK, 1.0);
        c.fill_triangle((hx + 5.2, hy - 1.3), (hx + 5.2, hy + 1.6), (hx + 13.0, hy + 0.5), [250, 198, 48], 1.0);
        c.fill_circle(hx + 10.0, hy + 1.0, 1.0, [224, 58, 52], 0.95);
        if p.blink {
            c.fill_capsule(hx + 1.0, hy - 1.2, hx + 3.8, hy - 1.2, 0.75, INK, 1.0);
        } else {
            c.fill_circle(hx + 2.4, hy - 1.3, 1.6, INK, 1.0);
            c.fill_circle(hx + 2.9, hy - 1.8, 0.55, [255, 255, 255], 0.98);
        }

        c.draw_effects(hx + 5.0, hy - 10.0, p, INK);
        return;
    }

    // Perched seagull on golden sand
    let cx = 44.0;
    let cy = FOOT_Y - 17.5 + (p.anim_time * 2.4).sin() * 0.6;
    c.fill_ellipse_rot(cx, FOOT_Y + 0.6, 12.5, 2.4, 0.0, [86, 62, 34], 0.28);
    // Yellow legs
    limb(&mut c, (cx - 3.0, cy + 8.0), (cx - 3.5, FOOT_Y - 1.5), 1.4, [246, 184, 42], [202, 138, 28]);
    limb(&mut c, (cx + 3.0, cy + 8.0), (cx + 3.5, FOOT_Y - 1.5), 1.4, [246, 184, 42], [202, 138, 28]);
    // Body + folded grey wing
    c.fill_ellipse_rot(cx, cy, 14.5, 9.2, -0.18, INK, 1.0);
    c.fill_ellipse_rot(cx, cy, 13.3, 8.0, -0.18, white, 1.0);
    c.fill_ellipse_rot(cx - 4.0, cy - 1.0, 11.2, 5.2, -0.22, INK, 1.0);
    c.fill_ellipse_rot(cx - 4.0, cy - 1.0, 10.0, 4.1, -0.22, wing_grey, 1.0);
    c.fill_capsule(cx - 12.0, cy + 1.0, cx - 17.5, cy + 2.8, 2.0, wing_dark, 1.0);
    // Head
    let hx = cx + 10.0;
    let hy = cy - 11.5;
    c.fill_circle(hx, hy, 8.2, INK, 1.0);
    c.fill_circle(hx, hy, 7.0, white, 1.0);
    c.fill_triangle((hx + 5.5, hy - 2.2), (hx + 5.5, hy + 2.4), (hx + 15.5, hy + 0.6), INK, 1.0);
    c.fill_triangle((hx + 5.8, hy - 1.3), (hx + 5.8, hy + 1.6), (hx + 14.0, hy + 0.5), [250, 198, 48], 1.0);
    c.fill_circle(hx + 11.0, hy + 1.0, 1.0, [224, 58, 52], 0.95);
    if sleeping || p.blink {
        c.fill_capsule(hx + 1.2, hy - 1.2, hx + 4.2, hy - 1.2, 0.75, INK, 1.0);
    } else {
        c.fill_circle(hx + 2.8, hy - 1.4, 1.65, INK, 1.0);
        c.fill_circle(hx + 3.3, hy - 1.9, 0.58, [255, 255, 255], 0.98);
    }

    c.draw_effects(hx + 6.0, hy - 11.0, p, INK);
}

/// Bồ nông (Pelican) — iconic beach pelican with big orange throat pouch & wide wings!
pub fn draw_pelican(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let body = [248, 244, 234];
    let shade = [208, 202, 192];
    let pouch = [248, 152, 46];
    let beak_top = [252, 206, 78];

    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged | BirdPose::Falling);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let cx = 40.0;
    let cy = if flying { 47.0 + (p.anim_time * 3.8).sin() * 2.2 } else { FOOT_Y - 19.0 + (p.anim_time * 2.2).sin() * 0.6 };

    if !flying {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, 14.0, 2.5, 0.0, [86, 62, 34], 0.28);
        limb(&mut c, (cx - 2.0, cy + 9.0), (cx - 3.0, FOOT_Y - 1.6), 1.7, pouch, [196, 108, 28]);
        limb(&mut c, (cx + 4.0, cy + 9.0), (cx + 5.0, FOOT_Y - 1.6), 1.7, pouch, [196, 108, 28]);
    } else {
        let flap = (p.flap_phase * 0.78).sin();
        let tip = (cx - 18.0, cy - 12.0 + flap * 20.0);
        c.fill_triangle((cx + 8.0, cy - 1.0), (cx - 8.0, cy + 2.0), tip, INK, 1.0);
        c.fill_triangle((cx + 7.0, cy - 1.0), (cx - 7.0, cy + 1.5), (tip.0 + 1.8, tip.1 + 1.5), shade, 1.0);
        c.fill_capsule(tip.0 + 1.5, tip.1 + 1.5, tip.0 - 5.0, tip.1 + 3.0, 2.1, [54, 58, 68], 1.0);
    }

    // Plump pelican torso
    c.fill_ellipse_rot(cx, cy, 16.2, 11.2, -0.1, INK, 1.0);
    c.fill_ellipse_rot(cx, cy, 15.0, 10.0, -0.1, shade, 1.0);
    c.fill_ellipse_rot(cx + 0.8, cy - 1.2, 13.4, 8.2, -0.1, body, 1.0);
    if !flying {
        c.fill_ellipse_rot(cx - 3.5, cy, 10.5, 6.2, -0.12, INK, 1.0);
        c.fill_ellipse_rot(cx - 3.5, cy, 9.4, 5.1, -0.12, shade, 1.0);
    }

    // Curved neck + head
    let hx = cx + 11.5;
    let hy = cy - 13.0;
    limb(&mut c, (cx + 8.5, cy - 3.0), (hx - 1.5, hy + 4.0), 4.2, body, shade);
    c.fill_circle(hx, hy, 8.0, INK, 1.0);
    c.fill_circle(hx, hy, 6.9, body, 1.0);

    // Big iconic orange throat pouch & long beak!
    c.fill_ellipse_rot(hx + 12.5, hy + 4.8, 10.2, 5.6, 0.08, INK, 1.0);
    c.fill_ellipse_rot(hx + 12.5, hy + 4.8, 9.0, 4.5, 0.08, pouch, 1.0);
    c.fill_capsule(hx + 5.0, hy + 0.2, hx + 25.0, hy + 1.8, 2.3, INK, 1.0);
    c.fill_capsule(hx + 5.2, hy + 0.2, hx + 24.4, hy + 1.8, 1.4, beak_top, 1.0);

    if sleeping || p.blink {
        c.fill_capsule(hx + 1.0, hy - 1.5, hx + 4.0, hy - 1.5, 0.75, INK, 1.0);
    } else {
        c.fill_circle(hx + 2.6, hy - 1.6, 1.7, INK, 1.0);
        c.fill_circle(hx + 3.1, hy - 2.1, 0.6, [255, 255, 255], 0.98);
    }

    c.draw_effects(hx + 6.0, hy - 11.0, p, INK);
}

/// Sao biển sống (Living Starfish) — chubby 5-armed beach starfish with sparkling eyes & rosy cheeks!
pub fn draw_starfish(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (col, hi, dot_col) = match variant {
        1 => ([252, 134, 62], [255, 186, 108], [255, 232, 156]),  // Sunny orange starfish
        2 => ([182, 104, 224], [218, 152, 248], [252, 214, 255]), // Lavender sea star
        _ => ([248, 104, 134], [255, 156, 178], [255, 222, 186]), // Coral pink starfish
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let hop = if p.swimming_in_sea { 6.5 + (p.anim_time * 3.8).sin() * 1.8 } else if walking { -p.walk_phase.sin().abs() * 4.5 } else { 0.0 };
    let tilt = if p.swimming_in_sea { (p.anim_time * 2.5).sin() * 0.22 } else if walking { p.walk_phase.sin() * 0.18 } else { 0.0 };

    if !dragged && !p.swimming_in_sea {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, 15.5, 2.6, 0.0, [86, 62, 34], 0.28);
    }

    let cx = 44.0;
    let cy = FOOT_Y - 17.5 + hop + if sleeping { 4.5 } else { 0.0 };
    let arm_len = 16.5;

    // 5 plump rounded starfish arms (outer ink then colored fill)
    for pass in 0..2 {
        for i in 0..5 {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * (TAU / 5.0) + tilt;
            let (sa, ca) = a.sin_cos();
            let tip = (cx + ca * arm_len, cy + sa * arm_len);
            if pass == 0 {
                c.fill_capsule(cx, cy, tip.0, tip.1, 6.2, INK, 1.0);
            } else {
                c.fill_capsule(cx, cy, tip.0, tip.1, 5.0, col, 1.0);
                c.fill_circle(cx + ca * (arm_len * 0.65), cy + sa * (arm_len * 0.65), 1.35, dot_col, 0.85);
            }
        }
    }
    c.fill_circle(cx, cy, 8.6, hi, 0.88);

    // Cute sparkling face in the center!
    if sleeping || p.blink {
        c.fill_capsule(cx - 4.8, cy - 1.0, cx - 1.8, cy - 1.0, 0.8, INK, 1.0);
        c.fill_capsule(cx + 2.2, cy - 1.0, cx + 5.2, cy - 1.0, 0.8, INK, 1.0);
    } else {
        c.fill_circle(cx - 3.2, cy - 1.2, 2.0, INK, 1.0);
        c.fill_circle(cx + 3.8, cy - 1.2, 2.0, INK, 1.0);
        c.fill_circle(cx - 3.8, cy - 1.9, 0.72, [255, 255, 255], 0.98);
        c.fill_circle(cx + 3.2, cy - 1.9, 0.72, [255, 255, 255], 0.98);
    }
    c.fill_circle(cx - 6.2, cy + 1.8, 1.6, [255, 192, 206], 0.7);
    c.fill_circle(cx + 6.6, cy + 1.8, 1.6, [255, 192, 206], 0.7);
    c.fill_capsule(cx - 1.5, cy + 2.5, cx + 1.8, cy + 2.5, 0.7, INK, 0.9);
    if p.swimming_in_sea {
        draw_tropical_swim_ripples(&mut c, cx, FOOT_Y - 2.5, 19.0, p.anim_time);
    }

    c.draw_effects(cx + 8.0, cy - 16.0, p, INK);
}

/// Ốc mượn hồn (Hermit Crab) — cute beach hermit crab carrying a striped spiral seashell!
pub fn draw_hermit_crab(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (shell, stripe, crab) = match variant {
        1 => ([242, 206, 152], [186, 114, 62], [238, 112, 62]),  // Caramel spiral shell
        2 => ([214, 178, 228], [142, 92, 168], [248, 138, 92]),  // Pastel lilac shell
        _ => ([246, 228, 198], [224, 112, 96], [236, 78, 58]),   // Coral-striped cream shell
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking { p.walk_phase.sin() } else { 0.0 };

    if !dragged && !p.swimming_in_sea {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, 19.0, 2.7, 0.0, [86, 62, 34], 0.28);
    }

    let cx = 40.0;
    let cy = FOOT_Y - 14.0 + if p.swimming_in_sea { 4.8 + (p.anim_time * 3.6).sin() * 1.5 } else if sleeping { 3.5 } else if walking { -step.abs() * 2.0 } else { 0.0 };

    // Spiral conch shell on back (tucked inside when sleeping!)
    c.fill_circle(cx - 10.5, cy - 1.5, 7.6, INK, 1.0);
    c.fill_circle(cx - 10.5, cy - 1.5, 6.4, stripe, 1.0);
    c.fill_circle(cx - 4.0, cy - 2.5, 11.2, INK, 1.0);
    c.fill_circle(cx - 4.0, cy - 2.5, 10.0, shell, 1.0);
    c.fill_ellipse_rot(cx + 3.5, cy - 1.0, 12.2, 11.4, 0.15, INK, 1.0);
    c.fill_ellipse_rot(cx + 3.5, cy - 1.0, 11.0, 10.2, 0.15, shell, 1.0);
    // Decorative spiral stripes
    c.fill_capsule(cx - 5.5, cy - 11.0, cx - 2.5, cy + 6.5, 1.8, stripe, 0.85);
    c.fill_capsule(cx + 2.5, cy - 11.2, cx + 6.5, cy + 7.5, 2.0, stripe, 0.85);

    if !sleeping {
        // Peeking red crab legs & claws!
        for i in 0..3 {
            let s = step * if i % 2 == 0 { 1.0 } else { -1.0 };
            let foot = (cx + 12.0 + i as f32 * 4.5 + s * 3.0, FOOT_Y - 1.8 - s.max(0.0) * 2.5);
            limb(&mut c, (cx + 10.0 + i as f32 * 2.0, cy + 4.5), foot, 1.7, crab, [176, 46, 36]);
        }
        // Little crab head & eye stalks peeking out
        let hx = cx + 15.0;
        let hy = cy + 2.0;
        c.fill_circle(hx, hy, 6.2, INK, 1.0);
        c.fill_circle(hx, hy, 5.1, crab, 1.0);
        for dx in [-1.5_f32, 3.2] {
            c.fill_capsule(hx + dx, hy - 3.5, hx + dx + 1.5, hy - 9.5, 1.2, INK, 1.0);
            c.fill_circle(hx + dx + 1.5, hy - 10.0, 2.5, INK, 1.0);
            c.fill_circle(hx + dx + 1.5, hy - 10.0, 1.7, [252, 252, 255], 1.0);
            if !p.blink {
                c.fill_circle(hx + dx + 2.0, hy - 10.0, 0.95, INK, 1.0);
            }
        }
        // Front pincer claw
        c.fill_ellipse_rot(hx + 8.5, hy + 2.0, 4.6, 3.0, -0.3, INK, 1.0);
        c.fill_ellipse_rot(hx + 8.5, hy + 2.0, 3.5, 2.1, -0.3, crab, 1.0);
    }
    if p.swimming_in_sea {
        draw_tropical_swim_ripples(&mut c, cx + 4.0, FOOT_Y - 2.5, 21.0, p.anim_time);
    }

    c.draw_effects(cx + 14.0, cy - 16.0, p, INK);
}

/// Hồng hạc (Flamingo) — vibrant tropical pink flamingo with graceful S-curve neck & one-leg balance!
pub fn draw_flamingo(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (pink, pink_hi, wing) = match variant {
        1 => ([255, 146, 178], [255, 198, 218], [236, 92, 136]), // Pastel rose flamingo
        2 => ([252, 126, 98], [255, 178, 152], [228, 78, 56]),   // Coral-peach flamingo
        _ => ([248, 102, 148], [255, 168, 198], [218, 64, 114]), // Classic hot-pink flamingo
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking { p.walk_phase.sin() } else { 0.0 };

    if !dragged && !p.swimming_in_sea {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, 12.0, 2.4, 0.0, [86, 62, 34], 0.28);
    }

    let cx = 42.0;
    let cy = FOOT_Y - if p.swimming_in_sea { 10.5 - (p.anim_time * 3.4).sin() * 1.4 } else { 28.0 }
        + if p.swimming_in_sea { 0.0 } else if walking { -step.abs() * 2.0 } else { (p.anim_time * 2.2).sin() * 0.6 };

    // Long slender flamingo legs (tucked beneath tropical water when swimming!)
    let leg_col = [232, 118, 142];
    if !p.swimming_in_sea {
        if walking {
            limb(&mut c, (cx - 1.5, cy + 7.0), (cx - 2.0 - step * 6.0, FOOT_Y - 1.6 - (-step).max(0.0) * 3.0), 1.4, leg_col, wing);
            limb(&mut c, (cx + 2.5, cy + 7.0), (cx + 2.0 + step * 6.0, FOOT_Y - 1.6 - step.max(0.0) * 3.0), 1.4, leg_col, wing);
        } else {
            // Iconic one-leg flamingo pose!
            limb(&mut c, (cx + 1.0, cy + 7.0), (cx + 1.0, FOOT_Y - 1.6), 1.45, leg_col, wing);
            limb(&mut c, (cx - 2.0, cy + 7.0), (cx + 5.0, cy + 16.0), 1.3, leg_col, wing);
            limb(&mut c, (cx + 5.0, cy + 16.0), (cx - 1.0, cy + 20.5), 1.3, leg_col, wing);
        }
    }

    // Oval pink body + folded wing
    c.fill_ellipse_rot(cx, cy, 13.8, 9.2, -0.1, INK, 1.0);
    c.fill_ellipse_rot(cx, cy, 12.6, 8.0, -0.1, pink, 1.0);
    c.fill_ellipse_rot(cx - 2.5, cy + 0.5, 9.0, 5.2, -0.15, wing, 0.92);
    c.fill_ellipse_rot(cx + 1.5, cy - 2.5, 7.2, 3.2, -0.1, pink_hi, 0.72);

    // Graceful S-curved neck & head
    let n1 = (cx + 11.5, cy - 4.0);
    let n2 = (cx + 7.5, cy - 15.5);
    let head = (cx + 13.0, cy - 23.0 + if sleeping { 9.0 } else { 0.0 });
    limb(&mut c, (cx + 8.0, cy - 1.0), n1, 2.3, pink, wing);
    limb(&mut c, n1, n2, 2.1, pink, wing);
    limb(&mut c, n2, head, 2.1, pink, wing);

    c.fill_circle(head.0, head.1, 6.2, INK, 1.0);
    c.fill_circle(head.0, head.1, 5.1, pink, 1.0);
    // Iconic downward-curved black-tipped flamingo beak!
    c.fill_capsule(head.0 + 4.0, head.1 - 0.5, head.0 + 9.2, head.1 + 0.8, 2.2, INK, 1.0);
    c.fill_capsule(head.0 + 4.2, head.1 - 0.5, head.0 + 8.6, head.1 + 0.8, 1.4, [246, 224, 218], 1.0);
    c.fill_capsule(head.0 + 8.6, head.1 + 0.8, head.0 + 10.6, head.1 + 5.2, 1.8, INK, 1.0);
    if sleeping || p.blink {
        c.fill_capsule(head.0 + 0.5, head.1 - 1.2, head.0 + 3.2, head.1 - 1.2, 0.7, INK, 1.0);
    } else {
        c.fill_circle(head.0 + 1.8, head.1 - 1.3, 1.45, INK, 1.0);
        c.fill_circle(head.0 + 2.2, head.1 - 1.8, 0.5, [255, 255, 255], 0.98);
    }

    if p.swimming_in_sea {
        draw_tropical_swim_ripples(&mut c, cx + 1.0, FOOT_Y - 2.5, 19.0, p.anim_time);
    }
    c.draw_effects(head.0 + 5.0, head.1 - 9.0, p, INK);
}

/// Cá heo (Dolphin) — playful turquoise-blue dolphin leaping joyfully along the sunny beach surf!
pub fn draw_dolphin(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (body, hi, belly) = match variant {
        1 => ([122, 178, 228], [168, 214, 250], [238, 248, 255]), // Sky-blue bottlenose
        2 => ([246, 152, 186], [255, 198, 218], [255, 240, 246]), // Rare pink river/lagoon dolphin!
        _ => ([74, 152, 206], [118, 194, 240], [228, 244, 254]),  // Classic ocean dolphin
    };

    let cx = 46.0;
    let leap = (p.anim_time * 4.0).sin() * 5.2;
    let cy = FOOT_Y - 19.0 + leap;
    let pitch = (p.anim_time * 4.0).cos() * 0.22;

    // Sweeping tail fluke
    let tw = (p.anim_time * 7.5).sin() * 3.8;
    limb(&mut c, (cx - 12.0, cy + 4.0), (cx - 24.0, cy + 7.5 + tw * 0.5), 3.6, body, body);
    c.fill_ellipse_rot(cx - 27.5, cy + 4.0 + tw, 6.8, 2.8, -0.5, INK, 1.0);
    c.fill_ellipse_rot(cx - 27.5, cy + 4.0 + tw, 5.7, 1.9, -0.5, body, 1.0);
    c.fill_ellipse_rot(cx - 27.5, cy + 10.5 + tw, 6.8, 2.8, 0.5, INK, 1.0);
    c.fill_ellipse_rot(cx - 27.5, cy + 10.5 + tw, 5.7, 1.9, 0.5, body, 1.0);

    // Curved dorsal fin
    c.fill_triangle((cx - 4.0, cy - 8.5), (cx + 4.5, cy - 8.0), (cx - 6.0, cy - 20.5), INK, 1.0);
    c.fill_triangle((cx - 3.0, cy - 8.8), (cx + 3.4, cy - 8.2), (cx - 4.8, cy - 18.6), body, 1.0);

    // Sleek arched dolphin body
    c.fill_ellipse_rot(cx, cy, 20.5, 9.6, pitch, INK, 1.0);
    c.fill_ellipse_rot(cx, cy, 19.2, 8.4, pitch, body, 1.0);
    c.fill_ellipse_rot(cx + 1.0, cy - 2.4, 15.0, 4.4, pitch, hi, 0.78);
    c.fill_ellipse_rot(cx + 3.5, cy + 4.4, 14.0, 4.0, pitch, belly, 0.96);

    // Long playful dolphin snout (rostrum)
    c.fill_capsule(cx + 15.0, cy + 0.5, cx + 26.5, cy + 2.0, 3.6, INK, 1.0);
    c.fill_capsule(cx + 15.0, cy + 0.5, cx + 25.8, cy + 2.0, 2.5, body, 1.0);
    c.fill_capsule(cx + 15.0, cy + 2.4, cx + 24.5, cy + 3.2, 1.0, INK, 0.88);

    // Pectoral flipper
    c.fill_ellipse_rot(cx + 2.5, cy + 8.0, 7.0, 3.0, 0.52, INK, 1.0);
    c.fill_ellipse_rot(cx + 2.5, cy + 8.0, 5.8, 2.1, 0.52, body, 1.0);

    // Glossy happy eye
    if p.blink {
        c.fill_capsule(cx + 11.2, cy - 1.6, cx + 14.2, cy - 1.6, 0.75, INK, 1.0);
    } else {
        c.fill_circle(cx + 12.8, cy - 1.8, 1.85, INK, 1.0);
        c.fill_circle(cx + 13.3, cy - 2.4, 0.68, [255, 255, 255], 0.98);
    }

    // Sparkling surf splashes underneath!
    let wx = (p.anim_time * 8.0).sin() * 2.5;
    c.fill_capsule(cx - 18.0 + wx, FOOT_Y - 2.0, cx + 22.0 + wx, FOOT_Y - 2.0, 2.0, [142, 228, 246], 0.72);
    c.fill_circle(cx - 14.0, FOOT_Y - 6.0 - leap.abs() * 0.6, 1.8, [240, 252, 255], 0.85);
    c.fill_circle(cx + 18.0, FOOT_Y - 5.5 - leap.abs() * 0.5, 1.6, [240, 252, 255], 0.85);

    c.draw_effects(cx + 12.0, cy - 16.0, p, INK);
}

/// Cún bãi biển (Beach Corgi) — cool golden Corgi wearing black sunglasses & tropical flower lei!
pub fn draw_beach_dog(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (fur, shade, lei) = match variant {
        1 => ([242, 214, 152], [198, 162, 98], [76, 212, 228]),  // Golden retriever + cyan lei
        2 => ([188, 134, 88], [138, 92, 56], [255, 218, 68]),    // Tan beach pup + yellow lei
        _ => ([238, 158, 76], [192, 114, 46], [255, 102, 152]),  // Classic Corgi + hibiscus pink lei
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking { p.walk_phase.sin() } else { 0.0 };

    if !dragged && !p.swimming_in_sea {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, 18.0, 2.8, 0.0, [86, 62, 34], 0.28);
    }

    let bob = if p.swimming_in_sea {
        7.5 + (p.anim_time * 4.2).sin() * 1.4
    } else if sleeping {
        5.5
    } else if walking {
        -step.abs() * 2.5
    } else {
        (p.anim_time * 3.0).sin() * 0.6
    };
    let cx = 42.0;
    let cy = FOOT_Y - 15.5 + bob;

    // Short bouncy Corgi legs (or dog-paddling front paw when swimming!)
    if p.swimming_in_sea {
        let pad = (p.anim_time * 9.5).sin() * 3.0;
        limb(&mut c, (cx + 9.5, cy + 3.0), (cx + 16.0 + pad, FOOT_Y - 1.5), 2.8, fur, shade);
    } else if !sleeping {
        for &(lx, s, col) in &[
            (cx - 10.5, -step, shade),
            (cx + 8.5, step, shade),
            (cx - 7.5, step, fur),
            (cx + 11.5, -step, fur),
        ] {
            let lift = s.max(0.0) * 2.8;
            let foot = (lx + s * 4.5, FOOT_Y - 1.8 - lift);
            limb(&mut c, (lx, cy + 4.5), foot, 2.7, col, shade);
            c.fill_circle(foot.0 + 0.8, foot.1, 2.0, [252, 250, 246], 1.0);
        }
    }

    // Wagging fluffy nub tail
    let wag = (p.anim_time * 10.0).sin() * 2.5;
    c.fill_ellipse_rot(cx - 16.5, cy - 4.0 + wag * 0.4, 4.8, 3.4, -0.5, INK, 1.0);
    c.fill_ellipse_rot(cx - 16.5, cy - 4.0 + wag * 0.4, 3.6, 2.4, -0.5, fur, 1.0);

    // Plump Corgi loaf torso + white belly
    c.fill_ellipse_rot(cx, cy, 16.0, 9.6, -0.04, INK, 1.0);
    c.fill_ellipse_rot(cx, cy, 14.8, 8.4, -0.04, shade, 1.0);
    c.fill_ellipse_rot(cx, cy - 1.4, 13.6, 6.8, -0.04, fur, 1.0);
    c.fill_ellipse_rot(cx + 2.0, cy + 4.5, 11.0, 3.6, 0.0, [252, 250, 246], 0.96);

    // Tropical flower lei around neck!
    for i in 0..4 {
        let fy = cy - 5.5 + i as f32 * 3.0;
        let fx = cx + 11.0 + i as f32 * 1.4;
        c.fill_circle(fx, fy, 2.6, INK, 0.9);
        c.fill_circle(fx, fy, 1.9, if i % 2 == 0 { lei } else { [255, 232, 92] }, 1.0);
    }

    // Head + big Corgi ears
    let hx = cx + 15.5;
    let hy = cy - 9.0;
    for &dx in &[-4.5_f32, 2.5] {
        c.fill_triangle((hx + dx - 3.8, hy - 4.0), (hx + dx + 3.8, hy - 4.0), (hx + dx, hy - 16.0), INK, 1.0);
        c.fill_triangle((hx + dx - 2.6, hy - 4.2), (hx + dx + 2.6, hy - 4.2), (hx + dx, hy - 14.0), fur, 1.0);
        c.fill_triangle((hx + dx - 1.3, hy - 5.0), (hx + dx + 1.3, hy - 5.0), (hx + dx, hy - 11.2), [252, 206, 212], 0.9);
    }
    c.fill_circle(hx, hy, 9.4, INK, 1.0);
    c.fill_circle(hx, hy, 8.2, fur, 1.0);
    c.fill_ellipse_rot(hx + 6.5, hy + 2.0, 5.2, 3.8, 0.05, [252, 250, 246], 1.0);
    c.fill_circle(hx + 10.6, hy + 0.8, 1.9, INK, 1.0);
    // Cool black beach sunglasses!
    c.fill_capsule(hx - 2.5, hy - 1.8, hx + 8.5, hy - 1.8, 1.3, INK, 1.0);
    c.fill_ellipse_rot(hx + 1.8, hy - 1.4, 3.4, 2.5, 0.0, [24, 28, 38], 1.0);
    c.fill_ellipse_rot(hx + 7.2, hy - 1.4, 3.2, 2.5, 0.0, [24, 28, 38], 1.0);
    c.fill_capsule(hx + 0.6, hy - 2.4, hx + 2.8, hy - 1.0, 0.55, [132, 224, 255], 0.85);
    c.fill_capsule(hx + 6.0, hy - 2.4, hx + 8.0, hy - 1.0, 0.55, [132, 224, 255], 0.85);
    // Happy pink tongue
    c.fill_ellipse_rot(hx + 7.2, hy + 5.2, 1.8, 2.4, 0.15, [252, 118, 146], 0.95);
    if p.swimming_in_sea {
        draw_tropical_swim_ripples(&mut c, cx + 2.0, FOOT_Y - 2.5, 21.0, p.anim_time);
    }

    c.draw_effects(hx + 6.0, hy - 14.0, p, INK);
}

#[cfg(test)]
mod tests {
    use super::super::{render_bird, render_edge, render_horizontal_edge, PetKind, CANVAS_SIZE};
    use super::*;

    #[test]
    fn all_beach_characters_and_edges_render_visible_pixels() {
        let mut buf = vec![0u8; (CANVAS_SIZE * CANVAS_SIZE * 4) as usize];
        for &kind in &PetKind::BEACH {
            for &pose in &[BirdPose::Flying, BirdPose::Perched, BirdPose::Walking, BirdPose::Sleeping, BirdPose::Climbing] {
                let p = RenderParams {
                    tree_climb: None,
                    primate_variant: 0,
                    tricycle: false,
                    roll_angle: 0.0,
                    pet_kind: kind,
                    pose,
                    facing_right: true,
                    anim_time: 1.25,
                    forest_stroke: None,
                    flap_phase: 0.5,
                    action_time: 0.4,
                    walk_phase: 0.8,
                    blink: false,
                    chirp_timer: 0.0,
                    heart_timer: 0.0,
                    hop_offset_y: 0.0,
                    tilt_rad: 0.0,
                    silk_anchor: None,
                    ledge_throw_time: None,
                    palette_idx: 0,
                    swimming_in_sea: false,
                };
                render_bird(&mut buf, &p);
                let visible = buf.chunks_exact(4).filter(|px| px[3] > 100).count();
                assert!(visible > 120, "{kind:?} in {pose:?} rendered too few pixels ({visible})");
            }
            assert_eq!(crate::edge::Style::for_pet(kind), crate::edge::Style::Beach);
        }

        let w = 640;
        let mut bot = vec![0u8; (w * crate::edge::WIDTH * 4) as usize];
        render_horizontal_edge(&mut bot, w, crate::edge::Style::Beach, &[], true);
        assert!(bot.chunks_exact(4).filter(|px| px[3] > 100).count() > 1500);

        let h = 480;
        let mut dunes = vec![0u8; (crate::edge::WIDTH * h * 4) as usize];
        render_edge(&mut dunes, h, false, crate::edge::Style::Beach, &[]);
        assert!(dunes.chunks_exact(4).filter(|px| px[3] > 100).count() > 1500);
    }
}
