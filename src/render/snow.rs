use super::{BirdPose, Canvas, RenderParams, CANVAS_SIZE, FOOT_Y};

const INK: [u8; 3] = [28, 36, 54];

fn limb(c: &mut Canvas<'_>, a: (f32, f32), b: (f32, f32), r: f32, col: [u8; 3], shade: [u8; 3]) {
    c.fill_capsule(a.0, a.1, b.0, b.1, r + 1.1, INK, 1.0);
    c.fill_capsule(a.0, a.1, b.0, b.1, r, shade, 1.0);
    c.fill_capsule(a.0 - 0.3, a.1 - 0.3, b.0 - 0.3, b.1 - 0.3, r * 0.68, col, 1.0);
}

fn draw_swim_ripples(c: &mut Canvas<'_>, cx: f32, y: f32, half_w: f32, anim_time: f32) {
    let shift = (anim_time * 7.5).sin() * 2.4;
    // Deep water cover below waterline
    c.fill_capsule(cx - half_w, y + 1.2, cx + half_w, y + 1.2, 3.0, [34, 118, 182], 0.88);
    // Bright foamy wake ripples
    c.fill_capsule(cx - half_w + 1.5 + shift, y - 0.4, cx + half_w - 1.5 + shift, y - 0.4, 1.8, [186, 234, 255], 0.86);
    c.fill_capsule(cx - half_w * 0.68 - shift, y + 0.8, cx + half_w * 0.68 - shift, y + 0.8, 1.3, [244, 252, 255], 0.94);
    // Splash droplets behind swimmer
    let splash = (anim_time * 11.0).sin().abs();
    c.fill_circle(cx - half_w - 2.5, y - 2.0 - splash * 3.5, 1.45, [232, 248, 255], 0.82);
    c.fill_circle(cx - half_w + 2.0, y - 1.2 - (1.0 - splash) * 2.8, 1.15, [244, 252, 255], 0.78);
}

/// Chim cánh cụt (Penguin) — waddling Arctic/Antarctic penguin with flipper flaps & cozy scarf variant.
pub fn draw_penguin(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (back, back_hi, cheek, scarf) = match variant {
        1 => ([42, 54, 76], [74, 92, 122], [255, 198, 72], Some([228, 56, 62])),  // Emperor + red scarf
        2 => ([54, 72, 98], [94, 118, 152], [255, 156, 178], Some([64, 184, 232])), // Baby blue penguin + cyan scarf
        _ => ([32, 36, 48], [64, 70, 88], [255, 206, 86], None),                  // Classic black-white emperor
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let climbing = p.pose == BirdPose::Climbing;
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking || climbing { p.walk_phase.sin() } else { 0.0 };

    if p.swimming_in_sea {
        // Horizontal swimming penguin slicing through the Arctic sea!
        let wy = FOOT_Y - 2.5;
        let bob = (p.anim_time * 4.5).sin() * 1.4;
        let cx = 44.0;
        let cy = wy - 5.5 + bob;
        c.fill_ellipse_rot(cx - 2.0, cy, 16.5, 8.2, -0.08, INK, 1.0);
        c.fill_ellipse_rot(cx - 2.0, cy, 15.2, 7.0, -0.08, back, 1.0);
        c.fill_ellipse_rot(cx - 1.0, cy + 2.6, 12.2, 3.8, -0.06, [248, 251, 255], 0.98);
        let stroke = (p.anim_time * 9.0).sin() * 0.55;
        c.fill_ellipse_rot(cx - 1.5, cy + 3.2, 8.6, 3.0, 0.35 + stroke, INK, 1.0);
        c.fill_ellipse_rot(cx - 1.5, cy + 3.2, 7.4, 2.1, 0.35 + stroke, back_hi, 1.0);
        let hx = cx + 13.5;
        let hy = cy - 4.8;
        c.fill_circle(hx, hy, 8.6, INK, 1.0);
        c.fill_circle(hx, hy, 7.4, back, 1.0);
        c.fill_ellipse_rot(hx + 3.0, hy + 1.2, 4.2, 4.5, 0.0, [248, 251, 255], 1.0);
        c.fill_ellipse_rot(hx + 0.4, hy + 4.4, 3.6, 2.2, 0.1, cheek, 0.85);
        if let Some(sc) = scarf {
            c.fill_capsule(cx + 4.0, cy - 3.5, cx + 11.0, cy - 0.5, 2.2, sc, 1.0);
        }
        c.fill_triangle((hx + 6.2, hy - 1.8), (hx + 6.2, hy + 2.2), (hx + 12.8, hy + 0.4), INK, 1.0);
        c.fill_triangle((hx + 6.4, hy - 1.1), (hx + 6.4, hy + 1.5), (hx + 11.4, hy + 0.3), [250, 158, 38], 1.0);
        if p.blink {
            c.fill_capsule(hx + 2.2, hy - 1.4, hx + 5.0, hy - 1.4, 0.75, INK, 1.0);
        } else {
            c.fill_circle(hx + 3.8, hy - 1.6, 1.85, INK, 1.0);
            c.fill_circle(hx + 4.3, hy - 2.2, 0.68, [255, 255, 255], 0.98);
        }
        draw_swim_ripples(&mut c, cx + 1.0, wy, 20.5, p.anim_time);
        c.draw_effects(hx + 5.0, hy - 10.0, p, INK);
        return;
    }

    if !dragged && !climbing {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, if sleeping { 16.0 } else { 11.5 }, 2.6, 0.0, [24, 42, 68], 0.28);
    }

    if sleeping {
        // Belly-down cozy nap on snow
        let gy = FOOT_Y - 7.5;
        c.fill_ellipse_rot(42.0, gy, 16.5, 8.2, 0.0, INK, 1.0);
        c.fill_ellipse_rot(42.0, gy, 15.2, 7.0, 0.0, back, 1.0);
        c.fill_ellipse_rot(42.0, gy + 2.2, 12.2, 4.4, 0.0, [246, 250, 255], 1.0);
        c.fill_circle(55.5, gy - 2.0, 8.2, INK, 1.0);
        c.fill_circle(55.5, gy - 2.0, 7.0, back, 1.0);
        c.fill_triangle((61.5, gy - 2.5), (61.5, gy + 1.0), (67.5, gy - 0.5), [248, 152, 38], 1.0);
        c.fill_capsule(55.0, gy - 3.0, 58.5, gy - 2.5, 0.8, [238, 244, 252], 0.9);
        c.draw_effects(56.0, gy - 12.0, p, INK);
        return;
    }

    let waddle = if walking { step * 0.14 } else { 0.0 };
    let bob = if walking { -step.abs() * 2.4 } else if dragged { (p.anim_time * 14.0).sin() * 1.4 } else { (p.anim_time * 2.4).sin() * 0.6 };
    let cx = 44.0;
    let by = FOOT_Y - 17.5 + bob;

    // Orange webbed feet
    for &(dx, s) in &[(-4.2_f32, -step), (4.2, step)] {
        let lift = s.max(0.0) * 3.0;
        let fy = if dragged { FOOT_Y - 3.0 + (p.anim_time * 16.0 + dx).sin() * 2.5 } else { FOOT_Y - 1.8 - lift };
        let fx = cx + dx + s * 3.2;
        c.fill_ellipse_rot(fx + 1.8, fy, 5.0, 2.5, 0.0, INK, 1.0);
        c.fill_ellipse_rot(fx + 1.8, fy, 3.8, 1.7, 0.0, [248, 148, 36], 1.0);
    }

    // Little tail nub
    c.fill_triangle((cx - 10.0, by + 9.0), (cx - 10.0, by + 14.0), (cx - 16.5, by + 13.5), INK, 1.0);
    c.fill_triangle((cx - 9.8, by + 9.8), (cx - 9.8, by + 13.2), (cx - 14.8, by + 12.8), back, 1.0);

    // Chubby oval penguin body
    c.fill_ellipse_rot(cx, by, 13.2, 16.8, waddle, INK, 1.0);
    c.fill_ellipse_rot(cx, by, 12.0, 15.6, waddle, back, 1.0);
    c.fill_ellipse_rot(cx - 2.5, by - 2.0, 6.5, 11.5, waddle, back_hi, 0.45);
    // White snow belly
    c.fill_ellipse_rot(cx + 2.6, by + 1.8, 8.6, 12.4, waddle, [248, 251, 255], 1.0);

    // Flapping flipper wing
    let flap = if dragged { -0.8 + (p.anim_time * 18.0).sin() * 0.5 } else if walking { 0.25 + step * 0.35 } else { 0.32 + (p.anim_time * 2.6).sin() * 0.08 };
    c.fill_ellipse_rot(cx - 4.5, by + 1.5, 4.4, 10.5, flap, INK, 1.0);
    c.fill_ellipse_rot(cx - 4.5, by + 1.5, 3.3, 9.2, flap, back_hi, 1.0);

    // Round penguin head
    let hx = cx + 1.5;
    let hy = by - 16.5;
    c.fill_circle(hx, hy, 10.6, INK, 1.0);
    c.fill_circle(hx, hy, 9.4, back, 1.0);
    // White cheek patch + warm golden neck blush
    c.fill_ellipse_rot(hx + 3.8, hy + 1.2, 5.2, 5.8, 0.0, [248, 251, 255], 1.0);
    c.fill_ellipse_rot(hx + 0.5, hy + 5.2, 4.6, 2.8, 0.15, cheek, 0.85);

    // Cozy scarf if variant has one
    if let Some(sc) = scarf {
        c.fill_capsule(cx - 8.5, by - 9.5, cx + 9.5, by - 8.5, 2.9, INK, 1.0);
        c.fill_capsule(cx - 8.0, by - 9.5, cx + 9.0, by - 8.5, 2.0, sc, 1.0);
        c.fill_capsule(cx - 6.0, by - 8.5, cx - 10.5, by - 2.0, 2.1, INK, 1.0);
        c.fill_capsule(cx - 6.0, by - 8.5, cx - 10.2, by - 2.2, 1.35, sc, 1.0);
    }

    // Orange beak
    c.fill_triangle((hx + 7.5, hy - 2.4), (hx + 7.5, hy + 2.8), (hx + 15.2, hy + 0.6), INK, 1.0);
    c.fill_triangle((hx + 7.8, hy - 1.5), (hx + 7.8, hy + 1.9), (hx + 13.8, hy + 0.5), [250, 158, 38], 1.0);

    // Cute expressive eye
    if p.blink {
        c.fill_capsule(hx + 3.0, hy - 1.6, hx + 6.4, hy - 1.6, 0.8, INK, 1.0);
    } else {
        c.fill_circle(hx + 4.8, hy - 1.8, 2.1, INK, 1.0);
        c.fill_circle(hx + 5.4, hy - 2.5, 0.78, [255, 255, 255], 0.98);
    }

    c.draw_effects(hx + 6.0, hy - 11.0, p, INK);
}

/// Gấu Bắc Cực (Polar Bear) — chunky snow-white Arctic bear with warm scarf & sturdy 4-legged stride.
pub fn draw_polar_bear(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (fur, shade, scarf) = match variant {
        1 => ([246, 250, 255], [198, 214, 232], Some([48, 168, 232])), // Ice-blue scarf
        2 => ([250, 248, 244], [208, 206, 214], Some([222, 58, 66])),  // Festive red scarf
        _ => ([248, 251, 255], [202, 216, 232], None),                 // Pure Arctic white
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let climbing = p.pose == BirdPose::Climbing;
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking || climbing { p.walk_phase.sin() } else { 0.0 };

    if p.swimming_in_sea {
        // Polar bear dog-paddling through the Arctic sea with head & back above water!
        let wy = FOOT_Y - 2.5;
        let bob = (p.anim_time * 3.6).sin() * 1.5;
        let cx = 42.0;
        let cy = wy - 5.5 + bob;
        c.fill_ellipse_rot(cx - 2.0, cy, 18.0, 9.2, -0.05, INK, 1.0);
        c.fill_ellipse_rot(cx - 2.0, cy, 16.8, 8.0, -0.05, shade, 1.0);
        c.fill_ellipse_rot(cx - 2.5, cy - 1.6, 15.2, 6.2, -0.05, fur, 1.0);
        let pad = (p.anim_time * 8.5).sin() * 3.2;
        limb(&mut c, (cx + 10.0, cy + 1.0), (cx + 16.5 + pad, wy - 0.5), 3.6, fur, shade);
        let hx = cx + 16.5;
        let hy = cy - 7.0;
        if let Some(sc) = scarf {
            c.fill_capsule(cx + 7.5, cy - 4.5, cx + 14.0, cy + 1.5, 3.0, sc, 1.0);
        }
        c.fill_circle(hx - 4.2, hy - 8.0, 3.6, INK, 1.0);
        c.fill_circle(hx - 4.2, hy - 8.0, 2.6, fur, 1.0);
        c.fill_circle(hx + 3.2, hy - 8.0, 3.6, INK, 1.0);
        c.fill_circle(hx + 3.2, hy - 8.0, 2.6, fur, 1.0);
        c.fill_circle(hx, hy, 9.6, INK, 1.0);
        c.fill_circle(hx, hy, 8.4, fur, 1.0);
        c.fill_ellipse_rot(hx + 7.0, hy + 1.8, 5.8, 4.2, 0.08, INK, 1.0);
        c.fill_ellipse_rot(hx + 7.0, hy + 1.8, 4.7, 3.2, 0.08, fur, 1.0);
        c.fill_ellipse_rot(hx + 10.6, hy + 0.5, 2.5, 1.9, 0.0, INK, 1.0);
        if p.blink {
            c.fill_capsule(hx + 2.0, hy - 1.8, hx + 5.0, hy - 1.8, 0.75, INK, 1.0);
        } else {
            c.fill_circle(hx + 3.6, hy - 2.0, 1.8, INK, 1.0);
            c.fill_circle(hx + 4.1, hy - 2.5, 0.65, [255, 255, 255], 0.95);
        }
        draw_swim_ripples(&mut c, cx + 2.0, wy, 22.0, p.anim_time);
        c.draw_effects(hx + 4.0, hy - 12.0, p, INK);
        return;
    }

    if !dragged && !climbing {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, if sleeping { 21.0 } else { 18.5 }, 3.0, 0.0, [24, 42, 68], 0.28);
    }

    if sleeping {
        let gy = FOOT_Y - 10.0;
        c.fill_ellipse_rot(40.0, gy, 19.5, 11.0, 0.0, INK, 1.0);
        c.fill_ellipse_rot(40.0, gy, 18.2, 9.8, 0.0, shade, 1.0);
        c.fill_ellipse_rot(39.0, gy - 1.5, 16.5, 8.0, 0.0, fur, 1.0);
        c.fill_circle(57.5, gy + 1.5, 9.5, INK, 1.0);
        c.fill_circle(57.5, gy + 1.5, 8.3, fur, 1.0);
        c.fill_circle(65.2, gy + 2.8, 2.3, INK, 1.0);
        c.fill_capsule(58.0, gy + 0.2, 61.5, gy + 0.6, 0.8, INK, 1.0);
        c.draw_effects(58.0, gy - 11.0, p, INK);
        return;
    }

    let bob = if walking { -step.abs() * 1.8 } else if dragged { (p.anim_time * 12.0).sin() * 1.4 } else { (p.anim_time * 2.0).sin() * 0.5 };
    let cx = 42.0;
    let cy = FOOT_Y - 18.5 + bob;

    // Back legs
    let bl = (cx - 12.0 - step * 5.0, FOOT_Y - 2.8 - (-step).max(0.0) * 2.5);
    let fl_back = (cx + 10.0 + step * 5.0, FOOT_Y - 2.8 - step.max(0.0) * 2.5);
    limb(&mut c, (cx - 11.0, cy + 5.0), bl, 4.4, shade, shade);
    limb(&mut c, (cx + 9.0, cy + 5.0), fl_back, 4.4, shade, shade);

    // Fluffy round pom-pom tail
    c.fill_circle(cx - 19.5, cy - 1.5, 4.4, INK, 1.0);
    c.fill_circle(cx - 19.5, cy - 1.5, 3.3, fur, 1.0);

    // Big bear torso
    c.fill_ellipse_rot(cx, cy, 19.8, 13.0, -0.04, INK, 1.0);
    c.fill_ellipse_rot(cx, cy, 18.5, 11.8, -0.04, shade, 1.0);
    c.fill_ellipse_rot(cx - 0.5, cy - 1.6, 17.2, 9.8, -0.04, fur, 1.0);

    // Front legs
    let br = (cx - 8.5 + step * 5.5, FOOT_Y - 2.6 - step.max(0.0) * 2.6);
    let fr = (cx + 13.0 - step * 5.5, FOOT_Y - 2.6 - (-step).max(0.0) * 2.6);
    limb(&mut c, (cx - 8.0, cy + 5.5), br, 4.6, fur, shade);
    limb(&mut c, (cx + 12.0, cy + 5.5), fr, 4.6, fur, shade);

    // Bear neck & head
    let hx = cx + 19.0;
    let hy = cy - 7.5;
    // Scarf around thick bear neck
    if let Some(sc) = scarf {
        c.fill_capsule(cx + 10.0, cy - 6.0, cx + 16.0, cy + 3.5, 3.8, INK, 1.0);
        c.fill_capsule(cx + 10.0, cy - 6.0, cx + 16.0, cy + 3.5, 2.7, sc, 1.0);
    }
    // Round ears
    c.fill_circle(hx - 4.5, hy - 8.8, 4.0, INK, 1.0);
    c.fill_circle(hx - 4.5, hy - 8.8, 2.9, fur, 1.0);
    c.fill_circle(hx + 3.5, hy - 8.8, 4.0, INK, 1.0);
    c.fill_circle(hx + 3.5, hy - 8.8, 2.9, fur, 1.0);
    // Head + broad snout
    c.fill_circle(hx, hy, 10.2, INK, 1.0);
    c.fill_circle(hx, hy, 9.0, fur, 1.0);
    c.fill_ellipse_rot(hx + 7.5, hy + 2.0, 6.4, 4.8, 0.08, INK, 1.0);
    c.fill_ellipse_rot(hx + 7.5, hy + 2.0, 5.2, 3.7, 0.08, fur, 1.0);
    // Shiny black nose
    c.fill_ellipse_rot(hx + 11.4, hy + 0.5, 2.8, 2.1, 0.0, INK, 1.0);
    c.fill_circle(hx + 11.0, hy - 0.2, 0.85, [186, 206, 232], 0.9);
    // Eye
    if p.blink {
        c.fill_capsule(hx + 2.4, hy - 2.0, hx + 5.6, hy - 2.0, 0.8, INK, 1.0);
    } else {
        c.fill_circle(hx + 4.0, hy - 2.2, 1.9, INK, 1.0);
        c.fill_circle(hx + 4.5, hy - 2.8, 0.7, [255, 255, 255], 0.95);
    }

    c.draw_effects(hx + 4.0, hy - 12.0, p, INK);
}

/// Cá voi Bắc Cực (Arctic Whale) — swims ONLY along the bottom taskbar ocean surface, spouting water!
pub fn draw_whale(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (body, hi, belly, orca) = match variant {
        1 => ([30, 36, 48], [62, 72, 92], [244, 248, 254], true),      // Orca killer whale!
        2 => ([226, 240, 250], [248, 252, 255], [194, 220, 240], false), // Beluga white whale!
        _ => ([48, 114, 178], [88, 162, 224], [216, 238, 252], false), // Classic blue whale!
    };

    let cx = 46.0;
    let bob = (p.anim_time * 2.8).sin() * 2.2;
    let cy = FOOT_Y - 14.5 + bob;
    let tail_wag = (p.anim_time * 5.2).sin() * 4.5;

    // Periodic water spout fountain from blowhole!
    let spout_cycle = (p.anim_time * 0.55) % 1.0;
    if spout_cycle < 0.42 {
        let t = spout_cycle / 0.42;
        let h = (t * std::f32::consts::PI).sin() * 22.0;
        let bx = cx + 6.0;
        let by = cy - 13.0;
        let col = [188, 238, 255];
        c.fill_capsule(bx, by, bx, by - h, 1.8, col, 0.85);
        c.fill_capsule(bx, by - h, bx - 7.5 * t, by - h + 4.5 * t, 1.4, [236, 250, 255], 0.82 * (1.0 - t * 0.4));
        c.fill_capsule(bx, by - h, bx + 7.5 * t, by - h + 4.5 * t, 1.4, [236, 250, 255], 0.82 * (1.0 - t * 0.4));
        c.fill_circle(bx - 8.5 * t, by - h + 6.5 * t, 1.7, [242, 252, 255], 0.78 * (1.0 - t * 0.5));
        c.fill_circle(bx + 8.5 * t, by - h + 6.5 * t, 1.7, [242, 252, 255], 0.78 * (1.0 - t * 0.5));
    }

    // Sweeping tail fluke
    let tail_base = (cx - 21.0, cy + 2.0 + tail_wag * 0.35);
    let tail_tip = (cx - 30.0, cy - 3.5 + tail_wag);
    limb(&mut c, (cx - 14.0, cy + 3.0), tail_base, 4.6, body, body);
    c.fill_ellipse_rot(tail_tip.0 - 2.0, tail_tip.1 - 4.0, 7.5, 3.2, -0.55, INK, 1.0);
    c.fill_ellipse_rot(tail_tip.0 - 2.0, tail_tip.1 - 4.0, 6.4, 2.3, -0.55, body, 1.0);
    c.fill_ellipse_rot(tail_tip.0 - 2.0, tail_tip.1 + 4.0, 7.5, 3.2, 0.55, INK, 1.0);
    c.fill_ellipse_rot(tail_tip.0 - 2.0, tail_tip.1 + 4.0, 6.4, 2.3, 0.55, body, 1.0);

    // Tall dorsal fin for Orca
    if orca {
        c.fill_triangle((cx - 4.0, cy - 11.0), (cx + 4.0, cy - 11.0), (cx - 7.5, cy - 25.0), INK, 1.0);
        c.fill_triangle((cx - 3.0, cy - 11.2), (cx + 2.8, cy - 11.2), (cx - 6.2, cy - 22.8), body, 1.0);
    }

    // Main plump whale body
    c.fill_ellipse_rot(cx + 1.0, cy, 24.0, 14.2, -0.04, INK, 1.0);
    c.fill_ellipse_rot(cx + 1.0, cy, 22.6, 13.0, -0.04, body, 1.0);
    c.fill_ellipse_rot(cx + 2.0, cy - 3.2, 18.0, 6.8, -0.05, hi, 0.72);
    // Light grooved belly
    c.fill_ellipse_rot(cx + 5.5, cy + 6.4, 16.5, 6.2, 0.04, belly, 0.96);
    if orca {
        // Iconic white eye patch
        c.fill_ellipse_rot(cx + 10.5, cy - 2.2, 4.6, 2.2, -0.2, [246, 250, 255], 0.96);
    }

    // Pectoral flipper
    let flip_a = 0.45 + (p.anim_time * 3.8).sin() * 0.16;
    c.fill_ellipse_rot(cx + 2.0, cy + 8.5, 8.2, 3.6, flip_a, INK, 1.0);
    c.fill_ellipse_rot(cx + 2.0, cy + 8.5, 7.0, 2.6, flip_a, body, 1.0);

    // Friendly smile & glossy eye
    c.fill_capsule(cx + 13.5, cy + 5.2, cx + 22.5, cy + 3.2, 0.95, INK, 0.92);
    if p.blink {
        c.fill_capsule(cx + 13.0, cy + 0.5, cx + 16.2, cy + 0.5, 0.8, INK, 1.0);
    } else {
        c.fill_circle(cx + 14.8, cy + 0.2, 2.1, INK, 1.0);
        c.fill_circle(cx + 15.4, cy - 0.5, 0.78, [255, 255, 255], 0.98);
    }

    // Sea surface ripples hugging the whale's belly!
    let wave_x = (p.anim_time * 8.0).sin() * 2.5;
    c.fill_capsule(cx - 20.0 + wave_x, FOOT_Y - 2.0, cx + 24.0 + wave_x, FOOT_Y - 2.0, 2.2, [196, 238, 255], 0.75);
    c.fill_capsule(cx - 14.0 - wave_x, FOOT_Y - 0.4, cx + 18.0 - wave_x, FOOT_Y - 0.4, 1.5, [242, 252, 255], 0.85);

    c.draw_effects(cx + 12.0, cy - 16.0, p, INK);
}

/// Người tuyết (Snowman) — cheerful 3-snowball snowman with carrot nose, stick arms, scarf & top hat.
pub fn draw_snowman(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (scarf, hat, hat_band) = match variant {
        1 => ([56, 182, 242], [46, 112, 198], [255, 224, 92]), // Blue winter beanie
        2 => ([64, 192, 112], [218, 48, 56], [248, 250, 255]), // Festive red hat
        _ => ([226, 54, 58], [38, 42, 56], [226, 54, 58]),     // Classic black top hat + red scarf
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let hop = if p.swimming_in_sea {
        -3.5 + (p.anim_time * 3.0).sin() * 1.8
    } else if walking {
        -p.walk_phase.sin().abs() * 5.2
    } else if dragged {
        (p.anim_time * 13.0).sin() * 1.5
    } else {
        0.0
    };

    if p.swimming_in_sea {
        // Snowman floating safely on a mini ice floe raft in the Arctic sea!
        let wy = FOOT_Y - 2.2;
        let fy = wy + (p.anim_time * 3.0).sin() * 1.4;
        c.fill_ellipse_rot(44.0, fy + 1.0, 20.5, 4.6, 0.0, [92, 186, 232], 0.85);
        c.fill_ellipse_rot(44.0, fy - 0.8, 19.2, 3.8, 0.0, [164, 206, 236], 0.96);
        c.fill_ellipse_rot(44.0, fy - 1.8, 17.8, 2.9, 0.0, [246, 252, 255], 0.99);
        draw_swim_ripples(&mut c, 44.0, wy + 1.2, 22.0, p.anim_time);
    } else if !dragged {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, 15.0, 2.8, 0.0, [24, 42, 68], 0.28);
    }

    let cx = 44.0;
    let b1y = FOOT_Y - 11.5 + hop;
    let b2y = b1y - 16.0 + if sleeping { 2.5 } else { 0.0 };
    let b3y = b2y - 14.5 + if sleeping { 2.5 } else { 0.0 };

    // Bottom snowball
    c.fill_circle(cx, b1y, 13.0, INK, 1.0);
    c.fill_circle(cx, b1y, 11.8, [208, 226, 244], 1.0);
    c.fill_circle(cx - 1.2, b1y - 1.2, 10.4, [248, 252, 255], 1.0);

    // Stick arms waving!
    let arm_wave = if walking { p.walk_phase.sin() * 4.5 } else { (p.anim_time * 2.8).sin() * 1.8 };
    let wood = [118, 76, 44];
    limb(&mut c, (cx - 8.5, b2y - 1.0), (cx - 21.0, b2y - 7.5 - arm_wave), 1.3, wood, [82, 52, 30]);
    limb(&mut c, (cx + 8.5, b2y - 1.0), (cx + 21.5, b2y - 8.0 + arm_wave), 1.3, wood, [82, 52, 30]);
    c.fill_capsule(cx + 18.0, b2y - 6.5 + arm_wave, cx + 22.5, b2y - 11.5 + arm_wave, 0.9, wood, 1.0);

    // Middle snowball + coal buttons
    c.fill_circle(cx, b2y, 10.6, INK, 1.0);
    c.fill_circle(cx, b2y, 9.4, [212, 228, 244], 1.0);
    c.fill_circle(cx - 1.0, b2y - 1.0, 8.2, [248, 252, 255], 1.0);
    c.fill_circle(cx + 3.5, b2y - 1.5, 1.5, INK, 1.0);
    c.fill_circle(cx + 3.8, b2y + 3.2, 1.5, INK, 1.0);

    // Cozy fluttering scarf
    c.fill_capsule(cx - 8.2, b2y - 7.8, cx + 8.6, b2y - 7.2, 2.8, INK, 1.0);
    c.fill_capsule(cx - 7.6, b2y - 7.8, cx + 8.0, b2y - 7.2, 1.9, scarf, 1.0);
    let fl = (p.anim_time * 5.0).sin() * 2.2;
    c.fill_capsule(cx - 5.0, b2y - 7.0, cx - 11.5, b2y + 0.5 + fl, 2.0, INK, 1.0);
    c.fill_capsule(cx - 5.0, b2y - 7.0, cx - 11.2, b2y + 0.3 + fl, 1.25, scarf, 1.0);

    // Head snowball
    c.fill_circle(cx, b3y, 8.8, INK, 1.0);
    c.fill_circle(cx, b3y, 7.6, [214, 230, 246], 1.0);
    c.fill_circle(cx - 0.8, b3y - 0.8, 6.7, [248, 252, 255], 1.0);

    // Carrot nose!
    c.fill_triangle((cx + 5.5, b3y - 1.6), (cx + 5.5, b3y + 2.2), (cx + 15.5, b3y + 0.4), INK, 1.0);
    c.fill_triangle((cx + 5.8, b3y - 0.9), (cx + 5.8, b3y + 1.5), (cx + 14.0, b3y + 0.4), [248, 128, 34], 1.0);

    // Coal eyes & smile
    if sleeping || p.blink {
        c.fill_capsule(cx + 1.5, b3y - 2.2, cx + 4.5, b3y - 2.2, 0.75, INK, 1.0);
    } else {
        c.fill_circle(cx + 3.2, b3y - 2.4, 1.55, INK, 1.0);
        c.fill_circle(cx + 6.2, b3y - 2.2, 1.35, INK, 1.0);
    }
    for i in 0..3 {
        c.fill_circle(cx + 2.0 + i as f32 * 2.2, b3y + 3.2 - (i == 1) as i32 as f32 * 0.6, 0.9, INK, 0.92);
    }

    // Top hat
    c.fill_capsule(cx - 9.0, b3y - 7.5, cx + 9.0, b3y - 7.5, 2.2, INK, 1.0);
    c.fill_capsule(cx - 8.4, b3y - 7.5, cx + 8.4, b3y - 7.5, 1.3, hat, 1.0);
    c.fill_capsule(cx, b3y - 9.0, cx, b3y - 16.0, 6.0, INK, 1.0);
    c.fill_capsule(cx, b3y - 9.0, cx, b3y - 15.6, 4.9, hat, 1.0);
    c.fill_capsule(cx - 4.8, b3y - 9.6, cx + 4.8, b3y - 9.6, 1.3, hat_band, 1.0);

    c.draw_effects(cx + 8.0, b3y - 16.0, p, INK);
}

/// Bigfoot / Yeti — giant shaggy snow-mountain creature with huge footprints & friendly tusks.
pub fn draw_bigfoot(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (fur, shade, face, accent) = match variant {
        1 => ([122, 86, 62], [82, 54, 38], [168, 128, 98], [244, 248, 255]),    // Classic brown Bigfoot
        2 => ([188, 206, 224], [134, 154, 178], [132, 156, 186], [108, 232, 255]), // Frost-blue alpine Yeti
        _ => ([238, 246, 254], [178, 204, 228], [142, 174, 208], [116, 214, 252]), // Classic white Snow Yeti!
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let climbing = p.pose == BirdPose::Climbing;
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking || climbing { p.walk_phase.sin() } else { 0.0 };

    if p.swimming_in_sea {
        // Bigfoot/Yeti swimming through icy water with shaggy shoulders & paddling arms!
        let wy = FOOT_Y - 2.5;
        let bob = (p.anim_time * 3.4).sin() * 1.5;
        let cx = 44.0;
        let sh_y = wy - 10.5 + bob;
        c.fill_ellipse_rot(cx, sh_y + 5.0, 14.5, 9.5, 0.0, INK, 1.0);
        c.fill_ellipse_rot(cx, sh_y + 5.0, 13.2, 8.2, 0.0, shade, 1.0);
        c.fill_ellipse_rot(cx + 0.5, sh_y + 3.5, 11.4, 6.8, 0.0, fur, 1.0);
        let pad = (p.anim_time * 7.5).sin() * 4.5;
        limb(&mut c, (cx + 8.0, sh_y + 3.0), (cx + 17.5 + pad, wy - 1.0), 4.0, fur, shade);
        c.fill_circle(cx + 17.5 + pad, wy - 1.0, 3.2, face, 1.0);
        let hx = cx + 2.0;
        let hy = sh_y - 8.5;
        c.fill_circle(hx, hy, 11.2, INK, 1.0);
        c.fill_circle(hx, hy, 10.0, shade, 1.0);
        c.fill_circle(hx - 0.6, hy - 0.8, 9.0, fur, 1.0);
        c.fill_triangle((hx - 4.8, hy - 8.5), (hx + 4.8, hy - 8.5), (hx, hy - 15.8), INK, 1.0);
        c.fill_triangle((hx - 3.6, hy - 8.3), (hx + 3.6, hy - 8.3), (hx, hy - 14.2), fur, 1.0);
        c.fill_ellipse_rot(hx + 3.2, hy + 0.8, 6.6, 5.8, 0.0, face, 1.0);
        if p.blink {
            c.fill_capsule(hx + 0.5, hy - 1.2, hx + 3.2, hy - 1.2, 0.8, INK, 1.0);
            c.fill_capsule(hx + 5.2, hy - 1.2, hx + 7.8, hy - 1.2, 0.8, INK, 1.0);
        } else {
            c.fill_circle(hx + 1.8, hy - 1.4, 1.7, INK, 1.0);
            c.fill_circle(hx + 6.4, hy - 1.4, 1.7, INK, 1.0);
            c.fill_circle(hx + 1.4, hy - 1.9, 0.6, [255, 255, 255], 0.95);
            c.fill_circle(hx + 6.0, hy - 1.9, 0.6, [255, 255, 255], 0.95);
        }
        c.fill_capsule(hx + 0.8, hy + 3.8, hx + 7.4, hy + 3.6, 1.0, INK, 0.95);
        c.fill_triangle((hx + 1.6, hy + 3.5), (hx + 3.2, hy + 3.5), (hx + 2.4, hy + 1.5), [255, 255, 255], 1.0);
        c.fill_triangle((hx + 5.4, hy + 3.5), (hx + 7.0, hy + 3.5), (hx + 6.2, hy + 1.5), [255, 255, 255], 1.0);
        draw_swim_ripples(&mut c, cx + 1.0, wy, 21.5, p.anim_time);
        c.draw_effects(hx + 8.0, hy - 14.0, p, INK);
        return;
    }

    if !dragged && !climbing {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, if sleeping { 20.5 } else { 16.5 }, 3.0, 0.0, [24, 42, 68], 0.30);
    }

    if sleeping {
        let gy = FOOT_Y - 10.5;
        c.fill_ellipse_rot(42.0, gy, 19.5, 11.2, 0.0, INK, 1.0);
        c.fill_ellipse_rot(42.0, gy, 18.2, 9.8, 0.0, shade, 1.0);
        c.fill_ellipse_rot(41.0, gy - 1.5, 16.2, 8.0, 0.0, fur, 1.0);
        c.fill_circle(57.0, gy - 2.0, 9.2, INK, 1.0);
        c.fill_circle(57.0, gy - 2.0, 8.0, fur, 1.0);
        c.fill_ellipse_rot(59.0, gy - 1.5, 5.2, 4.4, 0.0, face, 1.0);
        c.fill_capsule(57.0, gy - 2.8, 61.0, gy - 2.4, 0.85, INK, 1.0);
        c.draw_effects(58.0, gy - 13.0, p, INK);
        return;
    }

    let bob = if walking { -step.abs() * 2.6 } else if dragged { (p.anim_time * 13.0).sin() * 1.6 } else { (p.anim_time * 2.2).sin() * 0.8 };
    let cx = 44.0;
    let hip_y = FOOT_Y - 17.5 + bob;
    let sh_y = hip_y - 18.0;

    // Back leg + HUGE Bigfoot foot!
    let bf = if climbing {
        (cx + 10.0, hip_y + 13.0 - step * 5.0)
    } else if dragged {
        (cx - 5.0 + (p.anim_time * 14.0).sin() * 3.5, hip_y + 15.5)
    } else {
        (cx - 4.5 - step * 6.5, FOOT_Y - 2.6 - (-step).max(0.0) * 3.0)
    };
    limb(&mut c, (cx - 4.5, hip_y), bf, 4.8, shade, shade);
    c.fill_ellipse_rot(bf.0 + 3.2, bf.1 + 0.8, 7.6, 3.4, 0.0, INK, 1.0);
    c.fill_ellipse_rot(bf.0 + 3.2, bf.1 + 0.8, 6.4, 2.4, 0.0, face, 1.0);

    // Broad muscular shaggy torso
    c.fill_ellipse_rot(cx, (hip_y + sh_y) * 0.5, 14.6, 14.2, 0.0, INK, 1.0);
    c.fill_ellipse_rot(cx, (hip_y + sh_y) * 0.5, 13.4, 13.0, 0.0, shade, 1.0);
    c.fill_ellipse_rot(cx + 0.5, (hip_y + sh_y) * 0.5 - 1.5, 11.8, 11.2, 0.0, fur, 1.0);
    // Shaggy chest tuft
    c.fill_ellipse_rot(cx + 3.5, sh_y + 7.5, 7.0, 5.4, 0.0, accent, 0.35);

    // Front leg + HUGE Bigfoot foot!
    let ff = if climbing {
        (cx + 11.5, hip_y + 12.0 + step * 5.0)
    } else if dragged {
        (cx + 5.0 - (p.anim_time * 14.0).sin() * 3.5, hip_y + 15.5)
    } else {
        (cx + 4.5 + step * 6.5, FOOT_Y - 2.6 - step.max(0.0) * 3.0)
    };
    limb(&mut c, (cx + 4.5, hip_y), ff, 5.0, fur, shade);
    c.fill_ellipse_rot(ff.0 + 3.4, ff.1 + 0.8, 7.8, 3.5, 0.0, INK, 1.0);
    c.fill_ellipse_rot(ff.0 + 3.4, ff.1 + 0.8, 6.6, 2.5, 0.0, face, 1.0);

    // Long swinging gorilla-like arms!
    let hand = if climbing {
        (cx + 14.0, sh_y - 8.0 + step * 6.0)
    } else if dragged {
        (cx + 13.0, sh_y - 9.0)
    } else {
        (cx + 12.5 - step * 6.5, hip_y + 4.5)
    };
    limb(&mut c, (cx - 7.5, sh_y + 3.0), (cx - 14.0 + step * 5.0, hip_y + 4.0), 4.2, shade, shade);
    limb(&mut c, (cx + 7.0, sh_y + 3.0), hand, 4.4, fur, shade);
    c.fill_circle(hand.0, hand.1, 3.6, face, 1.0);

    // Shaggy Yeti head + horns/tuft + expressive face!
    let hx = cx + 2.0;
    let hy = sh_y - 10.5;
    c.fill_circle(hx, hy, 11.6, INK, 1.0);
    c.fill_circle(hx, hy, 10.4, shade, 1.0);
    c.fill_circle(hx - 0.6, hy - 0.8, 9.4, fur, 1.0);
    // Pointed snow-yeti crest tuft
    c.fill_triangle((hx - 5.0, hy - 9.0), (hx + 5.0, hy - 9.0), (hx, hy - 16.5), INK, 1.0);
    c.fill_triangle((hx - 3.8, hy - 8.8), (hx + 3.8, hy - 8.8), (hx, hy - 14.8), fur, 1.0);
    // Face mask
    c.fill_ellipse_rot(hx + 3.2, hy + 0.8, 6.8, 6.0, 0.0, face, 1.0);
    // Eyes
    if p.blink {
        c.fill_capsule(hx + 0.5, hy - 1.2, hx + 3.2, hy - 1.2, 0.8, INK, 1.0);
        c.fill_capsule(hx + 5.2, hy - 1.2, hx + 7.8, hy - 1.2, 0.8, INK, 1.0);
    } else {
        c.fill_circle(hx + 1.8, hy - 1.4, 1.7, INK, 1.0);
        c.fill_circle(hx + 6.4, hy - 1.4, 1.7, INK, 1.0);
        c.fill_circle(hx + 1.4, hy - 1.9, 0.6, [255, 255, 255], 0.95);
        c.fill_circle(hx + 6.0, hy - 1.9, 0.6, [255, 255, 255], 0.95);
    }
    // Grin with 2 cute little fangs
    c.fill_capsule(hx + 0.8, hy + 3.8, hx + 7.4, hy + 3.6, 1.0, INK, 0.95);
    c.fill_triangle((hx + 1.6, hy + 3.5), (hx + 3.2, hy + 3.5), (hx + 2.4, hy + 1.5), [255, 255, 255], 1.0);
    c.fill_triangle((hx + 5.4, hy + 3.5), (hx + 7.0, hy + 3.5), (hx + 6.2, hy + 1.5), [255, 255, 255], 1.0);

    c.draw_effects(hx + 8.0, hy - 14.0, p, INK);
}

/// Cú tuyết (Snowy Owl) — iconic Hedwig-style Arctic owl with big round head, heart-shaped facial disc,
/// glowing golden eyes, barred snowy plumage & graceful curved wings!
pub fn draw_snowy_owl(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (feather, shade, speck, eye_col) = match variant {
        1 => ([242, 246, 252], [186, 202, 224], [84, 98, 122], [255, 184, 38]),  // Silver-barred snowy owl
        2 => ([248, 246, 240], [202, 196, 186], [116, 100, 86], [108, 224, 255]), // Frost-cream owl + ice eyes
        _ => ([250, 252, 255], [194, 210, 230], [72, 84, 106], [255, 204, 40]),   // Classic Hedwig snowy owl
    };
    let disc_rim = [174, 192, 214];
    let beak_col = [52, 58, 72];
    let talon_col = [62, 68, 82];

    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged | BirdPose::Falling);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);

    // Helper: draw the iconic snowy-owl head (heart-shaped facial disc, big golden eyes, V-brow & small hooked beak).
    let draw_owl_head = |c: &mut Canvas<'_>, hx: f32, hy: f32, three_quarter: bool, closed: bool| {
        let (rx, ry) = if three_quarter { (11.2, 10.2) } else { (12.2, 10.6) };
        // Round fluffy owl head
        c.fill_ellipse_rot(hx, hy, rx + 1.1, ry + 1.1, 0.0, INK, 1.0);
        c.fill_ellipse_rot(hx, hy, rx, ry, 0.0, shade, 1.0);
        c.fill_ellipse_rot(hx + 0.3, hy - 0.6, rx - 0.9, ry - 0.9, 0.0, feather, 1.0);

        // Subtle snowy-owl dark crown speckles on forehead
        for &(dx, dy) in &[(-4.2, -6.8), (-0.8, -7.4), (2.6, -7.0)] {
            c.fill_ellipse_rot(hx + dx, hy + dy, 1.2, 0.65, 0.0, speck, 0.72);
        }

        // Signature heart-shaped facial disc framing both eyes cleanly INSIDE the head
        let (lx, rx_e, bx) = if three_quarter {
            (hx - 0.6, hx + 5.6, hx + 2.8)
        } else {
            (hx - 3.4, hx + 4.4, hx + 0.5)
        };
        let ey = hy - 0.4;
        let (dr_l, dr_r) = if three_quarter { (4.7, 4.1) } else { (4.8, 4.8) };
        c.fill_circle(lx, ey + 0.4, dr_l + 0.7, disc_rim, 0.72);
        c.fill_circle(rx_e, ey + 0.4, dr_r + 0.7, disc_rim, 0.72);
        c.fill_circle(lx, ey + 0.3, dr_l, [252, 254, 255], 0.98);
        c.fill_circle(rx_e, ey + 0.3, dr_r, [252, 254, 255], 0.98);

        // Big expressive owl eyes
        if closed {
            c.fill_capsule(lx - 2.2, ey + 0.2, lx + 1.8, ey + 0.6, 0.85, INK, 0.95);
            c.fill_capsule(rx_e - 1.8, ey + 0.6, rx_e + 2.0, ey + 0.2, 0.85, INK, 0.95);
        } else {
            let (er_l, er_r) = if three_quarter { (2.85, 2.55) } else { (3.0, 2.95) };
            for &(ex, er) in &[(lx, er_l), (rx_e, er_r)] {
                c.fill_circle(ex, ey, er + 0.65, INK, 1.0);
                c.fill_circle(ex, ey, er, eye_col, 1.0);
                c.fill_circle(ex + 0.2, ey, er * 0.54, INK, 1.0);
                c.fill_circle(ex - er * 0.26, ey - er * 0.28, er * 0.26, [255, 255, 255], 0.98);
            }
            // Classic soft V-shaped feathered owl brow ridge
            c.fill_capsule(lx - 3.0, ey - 3.6, bx, ey - 1.9, 1.05, feather, 0.98);
            c.fill_capsule(rx_e + 2.8, ey - 3.6, bx, ey - 1.9, 1.05, feather, 0.98);
            c.fill_capsule(lx - 2.8, ey - 4.1, bx, ey - 2.4, 0.55, disc_rim, 0.75);
            c.fill_capsule(rx_e + 2.6, ey - 4.1, bx, ey - 2.4, 0.55, disc_rim, 0.75);
        }

        // Neat small hooked owl beak tucked right between the eyes
        c.fill_triangle((bx - 1.8, ey + 1.4), (bx + 1.8, ey + 1.4), (bx + 0.2, ey + 5.2), INK, 1.0);
        c.fill_triangle((bx - 1.1, ey + 1.7), (bx + 1.1, ey + 1.7), (bx + 0.1, ey + 4.3), beak_col, 1.0);
        c.fill_circle(bx - 0.2, ey + 2.3, 0.45, [138, 148, 166], 0.85);
    };

    if flying {
        let bob = (p.anim_time * 4.0).sin() * 2.0;
        let flap = (p.flap_phase * 0.85).sin(); // -1 (wings up) .. +1 (wings down)
        let cx = 43.0;
        let cy = 48.0 + bob;

        // 1. Far (back) graceful curved wing behind the body
        let ba = -0.82 + flap * 0.48;
        let b_mid = (cx + 2.0 + ba.cos() * 11.0, cy - 3.0 + ba.sin() * 11.0);
        let b_tip = (b_mid.0 + (ba - 0.22).cos() * 13.0, b_mid.1 + (ba - 0.22).sin() * 13.0);
        c.fill_ellipse_rot(b_mid.0, b_mid.1, 12.0, 5.4, ba, INK, 1.0);
        c.fill_ellipse_rot(b_tip.0, b_tip.1, 10.5, 4.4, ba - 0.22, INK, 1.0);
        c.fill_ellipse_rot(b_mid.0, b_mid.1, 10.8, 4.3, ba, shade, 1.0);
        c.fill_ellipse_rot(b_tip.0, b_tip.1, 9.3, 3.3, ba - 0.22, shade, 1.0);
        for i in 0..3 {
            let t = i as f32 * 0.28;
            let fx = b_tip.0 - t * 6.0;
            let fy = b_tip.1 + t * 4.0;
            c.fill_ellipse_rot(fx - 3.5, fy + 1.5, 5.0, 1.8, ba - 0.35, INK, 0.95);
            c.fill_ellipse_rot(fx - 3.2, fy + 1.5, 4.0, 1.15, ba - 0.35, shade, 1.0);
        }

        // 2. Soft rounded barred fan tail behind body
        for i in -1_i32..=1 {
            let ang = 0.22 + i as f32 * 0.20;
            let tx = cx - 22.0 + (i.abs() as f32) * 1.8;
            let ty = cy + 6.5 + i as f32 * 3.4;
            c.fill_ellipse_rot(tx + 4.0, ty - 1.0, 9.5, 3.4, -ang, INK, 1.0);
            c.fill_ellipse_rot(tx + 4.0, ty - 1.0, 8.3, 2.3, -ang, feather, 1.0);
            c.fill_capsule(tx + 1.5, ty - 1.0, tx + 3.2, ty + 0.6, 0.75, speck, 0.80);
        }

        // 3. Plump aerodynamic snowy-owl torso
        c.fill_ellipse_rot(cx - 1.0, cy + 2.0, 15.2, 10.6, -0.18, INK, 1.0);
        c.fill_ellipse_rot(cx - 1.0, cy + 2.0, 14.0, 9.4, -0.18, shade, 1.0);
        c.fill_ellipse_rot(cx + 0.2, cy + 0.8, 12.6, 8.0, -0.18, feather, 1.0);
        for &(dx, dy) in &[(-5.0, 5.2), (0.0, 5.8), (5.0, 4.8)] {
            c.fill_ellipse_rot(cx + dx, cy + dy, 1.5, 0.75, -0.1, speck, 0.72);
        }

        // 4. Fluffy white tucked legs + dark talons under belly
        c.fill_circle(cx - 6.5, cy + 10.2, 3.6, INK, 1.0);
        c.fill_circle(cx - 6.5, cy + 10.2, 2.6, feather, 1.0);
        c.fill_capsule(cx - 6.0, cy + 12.2, cx - 9.8, cy + 13.6, 0.95, talon_col, 1.0);
        c.fill_capsule(cx - 4.4, cy + 11.8, cx - 7.8, cy + 14.2, 0.95, talon_col, 1.0);

        // 5. Near (front) broad curved feathered wing flapping smoothly!
        // Pivots from shoulder (cx - 1.5, cy - 0.5) backwards-and-up / backwards-and-down
        let sh = (cx - 1.5, cy - 0.5);
        let fa = std::f32::consts::PI + 0.55 - flap * 0.92; // sweeps from up-back to down-back
        let f_mid = (sh.0 + fa.cos() * 11.5, sh.1 + fa.sin() * 11.5);
        let f_tip = (f_mid.0 + (fa + 0.24).cos() * 13.5, f_mid.1 + (fa + 0.24).sin() * 13.5);
        // Wing outline pass
        c.fill_ellipse_rot(f_mid.0, f_mid.1, 13.2, 6.6, fa, INK, 1.0);
        c.fill_ellipse_rot(f_tip.0, f_tip.1, 11.6, 5.2, fa + 0.24, INK, 1.0);
        // Splayed rounded primary feathers at wingtip
        for i in 0..4 {
            let spread = (i as f32 - 1.5) * 0.16;
            let pa = fa + 0.28 + spread;
            let px = f_tip.0 + pa.cos() * 5.2;
            let py = f_tip.1 + pa.sin() * 5.2;
            c.fill_ellipse_rot(px, py, 5.6, 2.3, pa, INK, 1.0);
        }
        // Wing snow-white fill pass
        c.fill_ellipse_rot(f_mid.0, f_mid.1, 12.0, 5.4, fa, shade, 1.0);
        c.fill_ellipse_rot(f_mid.0, f_mid.1 - 0.8, 11.2, 4.4, fa, feather, 1.0);
        c.fill_ellipse_rot(f_tip.0, f_tip.1, 10.4, 4.1, fa + 0.24, feather, 1.0);
        for i in 0..4 {
            let spread = (i as f32 - 1.5) * 0.16;
            let pa = fa + 0.28 + spread;
            let px = f_tip.0 + pa.cos() * 5.0;
            let py = f_tip.1 + pa.sin() * 5.0;
            c.fill_ellipse_rot(px, py, 4.5, 1.5, pa, feather, 1.0);
            c.fill_circle(px + pa.cos() * 1.6, py + pa.sin() * 1.6, 0.9, speck, 0.82);
        }
        // Subtle snowy-owl barred markings across wing coverts
        c.fill_ellipse_rot(f_mid.0, f_mid.1 + 1.0, 2.2, 0.9, fa, speck, 0.78);
        c.fill_ellipse_rot(f_tip.0 + 1.5, f_tip.1 + 0.8, 2.0, 0.85, fa + 0.2, speck, 0.76);

        // 6. Iconic big round snowy-owl head
        let hx = cx + 12.5;
        let hy = cy - 7.0;
        draw_owl_head(&mut c, hx, hy, true, p.blink);

        c.draw_effects(hx + 7.0, hy - 12.0, p, INK);
        return;
    }

    // Perched / Sleeping Snowy Owl — classic plump upright Hedwig silhouette!
    let bob = if sleeping { 0.0 } else { (p.anim_time * 2.2).sin() * 0.55 };
    let cx = 44.0;
    let cy = FOOT_Y - 19.0 + bob;
    c.fill_ellipse_rot(cx, FOOT_Y + 0.7, 13.5, 2.7, 0.0, [24, 42, 68], 0.28);

    // Neat barred tail peeking behind bottom-left
    c.fill_ellipse_rot(cx - 8.5, FOOT_Y - 5.5, 4.2, 8.8, 0.34, INK, 1.0);
    c.fill_ellipse_rot(cx - 8.5, FOOT_Y - 5.5, 3.1, 7.6, 0.34, shade, 1.0);
    c.fill_capsule(cx - 10.6, FOOT_Y - 3.6, cx - 7.6, FOOT_Y - 4.4, 0.75, speck, 0.82);

    // Plump, cozy pear-shaped owl torso
    c.fill_ellipse_rot(cx, cy + 1.0, 14.2, 16.0, -0.04, INK, 1.0);
    c.fill_ellipse_rot(cx, cy + 1.0, 13.0, 14.8, -0.04, shade, 1.0);
    c.fill_ellipse_rot(cx + 0.8, cy, 11.8, 13.6, -0.04, feather, 1.0);

    // Neat snowy-owl chest & belly speckles
    for &(dx, dy) in &[(-1.5, -2.5), (3.2, -2.2), (7.0, -1.5), (-0.5, 3.0), (4.2, 3.2), (1.8, 8.2)] {
        c.fill_ellipse_rot(cx + dx, cy + dy, 1.45, 0.72, 0.0, speck, 0.68);
    }

    // Folded teardrop wing hugging the left side
    c.fill_ellipse_rot(cx - 7.8, cy + 1.8, 6.2, 12.8, 0.16, INK, 1.0);
    c.fill_ellipse_rot(cx - 7.8, cy + 1.8, 5.1, 11.6, 0.16, shade, 1.0);
    c.fill_ellipse_rot(cx - 7.4, cy + 1.2, 4.3, 10.6, 0.16, feather, 1.0);
    for i in 0..4 {
        let wy = cy - 4.8 + i as f32 * 4.0;
        c.fill_capsule(cx - 10.4, wy, cx - 5.4, wy + 0.9, 0.8, speck, 0.82);
    }

    // Fluffy white feathered owl "boots" + dark gripping talons
    for &fx in &[cx - 4.4, cx + 4.4] {
        c.fill_circle(fx, FOOT_Y - 3.6, 3.8, INK, 0.95);
        c.fill_circle(fx, FOOT_Y - 3.6, 2.9, feather, 1.0);
        c.fill_capsule(fx - 2.2, FOOT_Y - 1.2, fx - 0.6, FOOT_Y - 0.8, 1.0, talon_col, 1.0);
        c.fill_capsule(fx + 0.6, FOOT_Y - 1.2, fx + 2.2, FOOT_Y - 0.8, 1.0, talon_col, 1.0);
    }

    // Big round iconic owl head (tucked slightly lower when sleeping!)
    let hx = cx + 0.8;
    let hy = cy - 15.2 + if sleeping { 2.4 } else { 0.0 };
    draw_owl_head(&mut c, hx, hy, false, sleeping || p.blink);

    c.draw_effects(hx + 7.0, hy - 12.0, p, INK);
}

/// Tuần lộc (Reindeer) — Arctic caribou with branching antlers, cozy collar & glowing Rudolph nose!
pub fn draw_reindeer(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (coat, shade, belly, red_nose) = match variant {
        1 => ([168, 128, 92], [122, 86, 58], [238, 224, 202], false), // Tan Arctic caribou
        2 => ([218, 212, 206], [166, 162, 160], [248, 248, 250], true), // White winter reindeer + Rudolph nose
        _ => ([142, 92, 58], [98, 60, 36], [228, 206, 178], true),    // Classic Rudolph brown!
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking { p.walk_phase.sin() } else { 0.0 };

    if !dragged && !p.swimming_in_sea {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, 17.5, 2.8, 0.0, [24, 42, 68], 0.28);
    }

    let bob = if p.swimming_in_sea {
        11.5 + (p.anim_time * 3.8).sin() * 1.4
    } else if sleeping {
        6.0
    } else if walking {
        -step.abs() * 2.2
    } else {
        (p.anim_time * 2.4).sin() * 0.6
    };
    let cx = 42.0;
    let cy = FOOT_Y - 20.5 + bob;

    // 4 slender legs + dark hooves (hidden under water when swimming!)
    if !sleeping && !p.swimming_in_sea {
        for &(lx, s, col) in &[
            (cx - 11.0, -step, shade),
            (cx + 9.0, step, shade),
            (cx - 7.5, step, coat),
            (cx + 12.0, -step, coat),
        ] {
            let lift = s.max(0.0) * 3.0;
            let foot = (lx + s * 5.5, FOOT_Y - 2.0 - lift);
            limb(&mut c, (lx, cy + 5.0), foot, 2.3, col, shade);
            c.fill_circle(foot.0, foot.1, 2.0, INK, 1.0);
        }
    }

    // Little white tail
    c.fill_ellipse_rot(cx - 16.5, cy - 3.5, 4.4, 2.6, -0.5, INK, 1.0);
    c.fill_ellipse_rot(cx - 16.5, cy - 3.5, 3.2, 1.8, -0.5, belly, 1.0);

    // Body
    c.fill_ellipse_rot(cx, cy, 16.5, 9.6, -0.04, INK, 1.0);
    c.fill_ellipse_rot(cx, cy, 15.2, 8.4, -0.04, shade, 1.0);
    c.fill_ellipse_rot(cx - 0.5, cy - 1.2, 14.0, 6.8, -0.04, coat, 1.0);
    c.fill_ellipse_rot(cx + 2.0, cy + 4.4, 10.5, 3.4, 0.0, belly, 0.85);

    // Neck + red collar with golden jingle bell
    let hx = cx + 17.0;
    let hy = cy - 14.0;
    limb(&mut c, (cx + 10.5, cy - 3.0), (hx - 2.0, hy + 4.0), 4.6, coat, shade);
    c.fill_capsule(cx + 11.5, cy - 7.0, cx + 17.5, cy - 2.5, 2.0, [218, 48, 56], 1.0);
    c.fill_circle(cx + 17.5, cy - 1.0, 2.4, INK, 1.0);
    c.fill_circle(cx + 17.5, cy - 1.0, 1.6, [252, 206, 58], 1.0);

    // Branching antlers!
    let ant = [168, 134, 96];
    for &dx in &[-3.5_f32, 1.5] {
        let root = (hx + dx, hy - 6.5);
        let mid = (hx + dx - 2.5, hy - 15.5);
        let tip = (hx + dx + 2.0, hy - 22.0);
        limb(&mut c, root, mid, 1.3, ant, [118, 88, 58]);
        limb(&mut c, mid, tip, 1.1, ant, [118, 88, 58]);
        limb(&mut c, mid, (mid.0 - 5.5, mid.1 - 3.5), 1.0, ant, [118, 88, 58]);
        limb(&mut c, (mid.0 + 0.5, mid.1 - 3.0), (mid.0 + 6.0, mid.1 - 5.5), 0.95, ant, [118, 88, 58]);
    }

    // Head & snout
    c.fill_ellipse_rot(hx + 2.5, hy, 9.6, 6.2, 0.12, INK, 1.0);
    c.fill_ellipse_rot(hx + 2.5, hy, 8.4, 5.0, 0.12, coat, 1.0);
    // Glowing Rudolph red nose (or dark nose)
    if red_nose {
        c.fill_circle(hx + 11.2, hy + 1.2, 4.6, [255, 72, 72], 0.34);
        c.fill_circle(hx + 11.2, hy + 1.2, 2.8, INK, 1.0);
        c.fill_circle(hx + 11.2, hy + 1.2, 2.1, [242, 48, 52], 1.0);
        c.fill_circle(hx + 10.6, hy + 0.5, 0.75, [255, 224, 224], 0.95);
    } else {
        c.fill_circle(hx + 11.0, hy + 1.2, 2.2, INK, 1.0);
    }
    // Eye
    if sleeping || p.blink {
        c.fill_capsule(hx + 1.8, hy - 1.5, hx + 4.8, hy - 1.5, 0.75, INK, 1.0);
    } else {
        c.fill_circle(hx + 3.4, hy - 1.6, 1.75, INK, 1.0);
        c.fill_circle(hx + 3.9, hy - 2.2, 0.65, [255, 255, 255], 0.95);
    }

    if p.swimming_in_sea {
        draw_swim_ripples(&mut c, cx + 2.0, FOOT_Y - 2.5, 20.5, p.anim_time);
    }
    c.draw_effects(hx + 6.0, hy - 16.0, p, INK);
}

/// Hải cẩu bông (Arctic Seal Pup) — adorable fluffy harp seal pup with big glossy eyes & wiggling flippers.
pub fn draw_seal(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (fur, shade, spots, scarf) = match variant {
        1 => ([188, 198, 212], [136, 148, 166], true, None),                   // Spotted silver seal
        2 => ([248, 250, 255], [204, 218, 234], false, Some([246, 118, 168])), // Fluffy white pup + pink scarf
        _ => ([248, 252, 255], [206, 220, 236], false, None),                  // Classic white harp seal pup
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let scoot = if p.swimming_in_sea {
        4.5 + (p.anim_time * 4.0).sin() * 1.6
    } else if walking {
        -p.walk_phase.sin().abs() * 3.0
    } else {
        0.0
    };

    if !dragged && !p.swimming_in_sea {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, 20.5, 2.8, 0.0, [24, 42, 68], 0.28);
    }

    let cx = 42.0;
    let cy = FOOT_Y - 10.5 + scoot;

    // Back flippers wagging
    let wag = (p.anim_time * 5.0).sin() * 2.5;
    c.fill_ellipse_rot(cx - 21.0, cy + 2.0 + wag * 0.5, 8.2, 3.8, -0.25, INK, 1.0);
    c.fill_ellipse_rot(cx - 21.0, cy + 2.0 + wag * 0.5, 7.0, 2.7, -0.25, shade, 1.0);

    // Chubby sausage-shaped seal body
    c.fill_ellipse_rot(cx, cy, 19.5, 10.6, -0.08, INK, 1.0);
    c.fill_ellipse_rot(cx, cy, 18.2, 9.4, -0.08, shade, 1.0);
    c.fill_ellipse_rot(cx + 0.5, cy - 1.4, 16.8, 7.6, -0.08, fur, 1.0);
    if spots {
        c.fill_circle(cx - 6.0, cy - 2.0, 2.2, [104, 116, 134], 0.65);
        c.fill_circle(cx + 1.0, cy - 4.0, 1.7, [104, 116, 134], 0.65);
        c.fill_circle(cx - 11.0, cy + 1.0, 1.5, [104, 116, 134], 0.65);
    }

    // Front flipper
    let flip = if walking { 0.2 + p.walk_phase.sin() * 0.35 } else { 0.35 };
    c.fill_ellipse_rot(cx + 7.5, cy + 7.0, 7.6, 3.4, flip, INK, 1.0);
    c.fill_ellipse_rot(cx + 7.5, cy + 7.0, 6.4, 2.4, flip, fur, 1.0);

    // Round cute head
    let hx = cx + 16.5;
    let hy = cy - if sleeping { 2.5 } else { 7.5 };
    if let Some(sc) = scarf {
        c.fill_capsule(cx + 9.0, cy - 4.5, cx + 16.0, cy + 2.0, 2.8, INK, 1.0);
        c.fill_capsule(cx + 9.0, cy - 4.5, cx + 16.0, cy + 2.0, 1.9, sc, 1.0);
    }
    c.fill_circle(hx, hy, 10.2, INK, 1.0);
    c.fill_circle(hx, hy, 9.0, fur, 1.0);

    // Big glossy black seal pup eyes!
    if sleeping || p.blink {
        c.fill_capsule(hx + 1.5, hy - 1.2, hx + 4.8, hy - 1.2, 0.85, INK, 1.0);
    } else {
        c.fill_circle(hx + 3.2, hy - 1.4, 2.7, INK, 1.0);
        c.fill_circle(hx + 2.5, hy - 2.4, 1.0, [255, 255, 255], 0.98);
        c.fill_circle(hx + 4.2, hy - 0.5, 0.55, [255, 255, 255], 0.85);
    }
    // Tiny black button nose & rosy cheek
    c.fill_ellipse_rot(hx + 8.6, hy + 1.2, 2.1, 1.5, 0.0, INK, 1.0);
    c.fill_circle(hx + 0.5, hy + 2.4, 1.8, [255, 164, 186], 0.55);

    if p.swimming_in_sea {
        draw_swim_ripples(&mut c, cx + 2.0, FOOT_Y - 2.5, 22.0, p.anim_time);
    }
    c.draw_effects(hx + 5.0, hy - 12.0, p, INK);
}

/// Cáo Bắc Cực (Arctic Fox) — snow-white fox with huge fluffy tail, pink-tipped ears & nimble trot.
pub fn draw_arctic_fox(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (fur, shade, tail_tip) = match variant {
        1 => ([218, 228, 242], [164, 180, 204], [250, 252, 255]), // Blue-morph Arctic fox
        2 => ([246, 244, 240], [198, 198, 208], [156, 212, 248]), // Frost-tipped silver fox
        _ => ([248, 252, 255], [202, 218, 236], [248, 252, 255]), // Pure snow-white Arctic fox
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking { p.walk_phase.sin() } else { 0.0 };

    if !dragged && !p.swimming_in_sea {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, 17.5, 2.6, 0.0, [24, 42, 68], 0.26);
    }

    if sleeping {
        // Curled up under big fluffy tail
        let gy = FOOT_Y - 7.5;
        c.fill_ellipse_rot(42.0, gy, 16.5, 8.2, 0.0, INK, 1.0);
        c.fill_ellipse_rot(42.0, gy, 15.2, 7.0, 0.0, fur, 1.0);
        c.fill_ellipse_rot(48.0, gy + 2.5, 11.5, 5.2, -0.1, shade, 0.9);
        c.fill_circle(53.0, gy - 2.0, 7.2, INK, 1.0);
        c.fill_circle(53.0, gy - 2.0, 6.0, fur, 1.0);
        c.fill_capsule(52.5, gy - 2.2, 56.0, gy - 1.8, 0.8, INK, 1.0);
        c.draw_effects(54.0, gy - 11.0, p, INK);
        return;
    }

    let bob = if p.swimming_in_sea {
        9.0 + (p.anim_time * 4.2).sin() * 1.4
    } else if walking {
        -step.abs() * 2.4
    } else {
        (p.anim_time * 2.6).sin() * 0.6
    };
    let cx = 44.0;
    let cy = FOOT_Y - 16.5 + bob;

    // HUGE fluffy Arctic fox tail waving behind!
    let tw = (p.anim_time * 3.8).sin() * 3.0;
    c.fill_ellipse_rot(cx - 18.0, cy - 3.5 + tw * 0.5, 13.5, 7.2, -0.35 + tw * 0.04, INK, 1.0);
    c.fill_ellipse_rot(cx - 18.0, cy - 3.5 + tw * 0.5, 12.2, 6.0, -0.35 + tw * 0.04, shade, 1.0);
    c.fill_ellipse_rot(cx - 19.5, cy - 4.5 + tw * 0.5, 9.6, 4.6, -0.35 + tw * 0.04, tail_tip, 1.0);

    // Nimble legs (hidden under water when swimming!)
    if !p.swimming_in_sea {
        for &(lx, s, col) in &[
            (cx - 8.5, -step, shade),
            (cx + 7.5, step, shade),
            (cx - 5.5, step, fur),
            (cx + 10.5, -step, fur),
        ] {
            let lift = s.max(0.0) * 2.8;
            let foot = (lx + s * 5.2, FOOT_Y - 2.0 - lift);
            limb(&mut c, (lx, cy + 4.0), foot, 2.3, col, shade);
        }
    }

    // Sleek fox torso
    c.fill_ellipse_rot(cx, cy, 13.8, 8.2, -0.05, INK, 1.0);
    c.fill_ellipse_rot(cx, cy, 12.5, 7.0, -0.05, shade, 1.0);
    c.fill_ellipse_rot(cx, cy - 1.2, 11.4, 5.6, -0.05, fur, 1.0);

    // Head + pointed fox ears + cute pointed snout
    let hx = cx + 13.5;
    let hy = cy - 9.0;
    for &dx in &[-4.5_f32, 2.0] {
        c.fill_triangle((hx + dx - 3.5, hy - 4.0), (hx + dx + 3.5, hy - 4.0), (hx + dx, hy - 14.5), INK, 1.0);
        c.fill_triangle((hx + dx - 2.4, hy - 4.2), (hx + dx + 2.4, hy - 4.2), (hx + dx, hy - 12.6), fur, 1.0);
        c.fill_triangle((hx + dx - 1.2, hy - 5.0), (hx + dx + 1.2, hy - 5.0), (hx + dx, hy - 10.4), [248, 186, 202], 0.85);
    }
    c.fill_circle(hx, hy, 8.8, INK, 1.0);
    c.fill_circle(hx, hy, 7.6, fur, 1.0);
    // Pointed snout
    c.fill_triangle((hx + 4.5, hy - 2.8), (hx + 4.5, hy + 4.4), (hx + 14.5, hy + 1.2), INK, 1.0);
    c.fill_triangle((hx + 4.8, hy - 1.8), (hx + 4.8, hy + 3.4), (hx + 13.0, hy + 1.1), fur, 1.0);
    c.fill_circle(hx + 13.5, hy + 1.0, 1.75, INK, 1.0);
    // Bright amber/dark eye
    if p.blink {
        c.fill_capsule(hx + 1.8, hy - 1.4, hx + 4.8, hy - 1.4, 0.75, INK, 1.0);
    } else {
        c.fill_circle(hx + 3.4, hy - 1.6, 1.85, INK, 1.0);
        c.fill_circle(hx + 3.9, hy - 2.2, 0.68, [255, 255, 255], 0.98);
    }

    if p.swimming_in_sea {
        draw_swim_ripples(&mut c, cx + 1.0, FOOT_Y - 2.5, 20.5, p.anim_time);
    }
    c.draw_effects(hx + 6.0, hy - 13.0, p, INK);
}

#[cfg(test)]
mod tests {
    use super::super::{render_bird, render_edge, render_horizontal_edge, PetKind, CANVAS_SIZE};
    use super::*;

    #[test]
    fn all_snow_characters_and_edges_render_visible_pixels() {
        let mut buf = vec![0u8; (CANVAS_SIZE * CANVAS_SIZE * 4) as usize];
        for &kind in &PetKind::SNOW {
            for &pose in &[BirdPose::Flying, BirdPose::Perched, BirdPose::Walking, BirdPose::Sleeping] {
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
            assert_eq!(crate::edge::Style::for_pet(kind), crate::edge::Style::Snow);
        }

        let w = 640;
        let mut sea = vec![0u8; (w * crate::edge::WIDTH * 4) as usize];
        render_horizontal_edge(&mut sea, w, crate::edge::Style::Snow, &[], true);
        assert!(sea.chunks_exact(4).filter(|px| px[3] > 100).count() > 1200);

        let mut top_snow = vec![0u8; (w * crate::edge::WIDTH * 4) as usize];
        render_horizontal_edge(&mut top_snow, w, crate::edge::Style::Snow, &[], false);
        assert!(top_snow.chunks_exact(4).filter(|px| px[3] > 100).count() > 1000);

        let h = 480;
        let mut side = vec![0u8; (crate::edge::WIDTH * h * 4) as usize];
        render_edge(&mut side, h, false, crate::edge::Style::Snow, &[]);
        assert!(side.chunks_exact(4).filter(|px| px[3] > 100).count() > 1000);
    }
}
