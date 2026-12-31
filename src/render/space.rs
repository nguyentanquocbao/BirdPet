use super::{BirdPose, Canvas, RenderParams, CANVAS_SIZE, FOOT_Y};
use std::f32::consts::PI;

const INK: [u8; 3] = [24, 24, 38];

fn limb(c: &mut Canvas<'_>, a: (f32, f32), b: (f32, f32), r: f32, col: [u8; 3], shade: [u8; 3]) {
    c.fill_capsule(a.0, a.1, b.0, b.1, r + 1.1, INK, 1.0);
    c.fill_capsule(a.0, a.1, b.0, b.1, r, shade, 1.0);
    c.fill_capsule(a.0 - 0.35, a.1 - 0.35, b.0 - 0.35, b.1 - 0.35, r * 0.66, col, 1.0);
}

fn star4(c: &mut Canvas<'_>, cx: f32, cy: f32, r: f32, col: [u8; 3], alpha: f32) {
    if alpha <= 0.02 {
        return;
    }
    c.fill_capsule(cx - r, cy, cx + r, cy, (r * 0.22).max(0.45), col, alpha);
    c.fill_capsule(cx, cy - r, cx, cy + r, (r * 0.22).max(0.45), col, alpha);
    c.fill_circle(cx, cy, (r * 0.34).max(0.6), [255, 255, 255], alpha);
}

/// Tàu vũ trụ (Spaceship) — sleek sci-fi starfighter with glowing plasma thrusters and cockpit canopy.
pub fn draw_spaceship(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (hull, shade, accent, glow) = match variant {
        1 => ([226, 232, 244], [156, 168, 190], [232, 66, 72], [255, 168, 52]),   // Red-silver interceptor
        2 => ([136, 98, 206], [84, 56, 142], [248, 206, 78], [134, 242, 255]),    // Galactic violet-gold
        _ => ([234, 242, 252], [164, 180, 204], [48, 168, 248], [86, 238, 255]),  // Starfleet blue-white
    };

    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged | BirdPose::Falling);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let bob = if sleeping {
        0.0
    } else if flying {
        (p.anim_time * 5.2).sin() * 2.4
    } else {
        (p.anim_time * 2.4).sin() * 1.1
    };

    let cx = 46.0;
    let cy = if sleeping { FOOT_Y - 12.0 } else if flying { 44.0 + bob } else { FOOT_Y - 18.0 + bob };

    if !flying {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, 17.5, 2.8, 0.0, [18, 22, 40], 0.32);
    }

    // Plasma thruster flames when active
    if !sleeping {
        let pulse = 0.78 + 0.28 * (p.anim_time * 24.0 + p.flap_phase).sin();
        let flame_len = (if flying { 19.0 } else { 9.5 }) * pulse;
        for dy in [-6.0_f32, 6.0] {
            let ex = cx - 19.0;
            let ey = cy + dy;
            c.fill_triangle(
                (ex, ey - 3.6),
                (ex, ey + 3.6),
                (ex - flame_len, ey),
                glow,
                0.85,
            );
            c.fill_triangle(
                (ex, ey - 1.9),
                (ex, ey + 1.9),
                (ex - flame_len * 0.62, ey),
                [255, 255, 255],
                0.95,
            );
        }
    }

    // Swept upper & lower wings
    for sign in [-1.0_f32, 1.0] {
        let p0 = (cx + 4.0, cy + sign * 4.5);
        let p1 = (cx - 17.5, cy + sign * 21.0);
        let p2 = (cx - 21.0, cy + sign * 14.5);
        let p3 = (cx - 13.0, cy + sign * 3.5);
        c.fill_triangle(p0, p1, p2, INK, 1.0);
        c.fill_triangle(p0, p2, p3, INK, 1.0);
        c.fill_triangle(
            (p0.0 - 0.6, p0.1),
            (p1.0 + 1.4, p1.1 - sign * 1.4),
            (p2.0 + 1.4, p2.1 - sign * 0.8),
            shade,
            1.0,
        );
        c.fill_triangle(
            (p0.0 - 0.6, p0.1),
            (p2.0 + 1.4, p2.1 - sign * 0.8),
            (p3.0 + 0.5, p3.1),
            hull,
            1.0,
        );
        // Wingtip laser cannon & accent stripe
        c.fill_capsule(cx - 16.0, cy + sign * 16.8, cx - 5.5, cy + sign * 15.8, 1.7, INK, 1.0);
        c.fill_capsule(cx - 15.5, cy + sign * 16.8, cx - 6.0, cy + sign * 15.8, 1.0, accent, 1.0);
    }

    // Twin engine pods
    for dy in [-6.0_f32, 6.0] {
        c.fill_capsule(cx - 19.0, cy + dy, cx - 10.5, cy + dy, 4.3, INK, 1.0);
        c.fill_capsule(cx - 18.6, cy + dy, cx - 10.8, cy + dy, 3.1, shade, 1.0);
        c.fill_capsule(cx - 17.5, cy + dy - 0.8, cx - 11.5, cy + dy - 0.8, 1.3, hull, 0.9);
    }

    // Main streamlined fuselage
    c.fill_ellipse_rot(cx + 1.5, cy, 23.0, 9.2, 0.0, INK, 1.0);
    c.fill_ellipse_rot(cx + 1.5, cy, 21.5, 7.8, 0.0, shade, 1.0);
    c.fill_ellipse_rot(cx + 2.5, cy - 1.3, 19.5, 5.6, 0.0, hull, 1.0);

    // Nose accent cone
    c.fill_triangle(
        (cx + 16.5, cy - 4.2),
        (cx + 16.5, cy + 4.2),
        (cx + 27.0, cy),
        INK,
        1.0,
    );
    c.fill_triangle(
        (cx + 16.8, cy - 3.0),
        (cx + 16.8, cy + 3.0),
        (cx + 25.0, cy),
        accent,
        1.0,
    );

    // Accent racing stripe along body
    c.fill_capsule(cx - 13.0, cy + 1.4, cx + 14.5, cy + 1.4, 1.6, accent, 0.95);

    // Cockpit glass canopy
    c.fill_ellipse_rot(cx + 6.5, cy - 2.4, 8.8, 4.8, 0.08, INK, 1.0);
    c.fill_ellipse_rot(cx + 6.5, cy - 2.4, 7.4, 3.7, 0.08, [34, 118, 186], 1.0);
    c.fill_ellipse_rot(cx + 7.5, cy - 3.4, 5.2, 2.0, 0.08, [142, 238, 255], 0.92);
    c.fill_circle(cx + 10.0, cy - 3.8, 1.1, [255, 255, 255], 0.95);

    // Landing struts when perched
    if !flying {
        let foot_top = cy + 6.5;
        limb(&mut c, (cx - 7.0, foot_top), (cx - 10.5, FOOT_Y - 1.0), 1.3, shade, [92, 102, 122]);
        limb(&mut c, (cx + 8.0, foot_top), (cx + 11.0, FOOT_Y - 1.0), 1.3, shade, [92, 102, 122]);
    }

    c.draw_effects(cx + 8.0, cy - 10.0, p, INK);
}

/// Tên lửa (Rocket) — retro-futuristic space rocket with fins, porthole, and roaring booster flame.
pub fn draw_rocket(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (body, shade, nose, stripe) = match variant {
        1 => ([236, 240, 248], [174, 184, 202], [44, 146, 238], [255, 198, 52]),  // Blue-gold Apollo
        2 => ([248, 238, 214], [198, 182, 148], [244, 134, 38], [62, 198, 186]),  // Orange-teal retro
        _ => ([246, 248, 252], [182, 192, 210], [228, 58, 56], [228, 58, 56]),    // Classic red-white
    };

    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged | BirdPose::Falling);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);

    if flying {
        // Horizontal-tilted flight across the sky!
        let bob = (p.anim_time * 6.0).sin() * 2.2;
        let cx = 47.0;
        let cy = 44.0 + bob;

        // Booster flame + puffing exhaust
        let pulse = 0.8 + 0.28 * (p.anim_time * 26.0 + p.flap_phase).sin();
        let flen = 22.0 * pulse;
        c.fill_triangle((cx - 19.0, cy - 6.0), (cx - 19.0, cy + 6.0), (cx - 19.0 - flen, cy), [255, 118, 32], 0.92);
        c.fill_triangle((cx - 19.0, cy - 3.8), (cx - 19.0, cy + 3.8), (cx - 19.0 - flen * 0.7, cy), [255, 224, 72], 0.96);
        c.fill_triangle((cx - 19.0, cy - 1.8), (cx - 19.0, cy + 1.8), (cx - 19.0 - flen * 0.4, cy), [255, 255, 242], 0.98);
        let puff = (p.anim_time * 8.0).sin() * 2.0;
        c.fill_circle(cx - 24.0 - flen * 0.7, cy + puff, 3.2, [226, 234, 248], 0.45);
        c.fill_circle(cx - 29.0 - flen * 0.8, cy - puff * 0.8, 2.4, [226, 234, 248], 0.30);

        // Top & bottom swept fins
        for sign in [-1.0_f32, 1.0] {
            c.fill_triangle(
                (cx - 8.0, cy + sign * 8.5),
                (cx - 22.0, cy + sign * 18.0),
                (cx - 19.5, cy + sign * 6.5),
                INK,
                1.0,
            );
            c.fill_triangle(
                (cx - 9.0, cy + sign * 8.0),
                (cx - 20.2, cy + sign * 15.8),
                (cx - 18.4, cy + sign * 6.8),
                nose,
                1.0,
            );
        }

        // Nozzle
        c.fill_capsule(cx - 20.0, cy - 4.2, cx - 20.0, cy + 4.2, 3.0, INK, 1.0);
        c.fill_capsule(cx - 19.5, cy - 3.6, cx - 19.5, cy + 3.6, 2.0, [88, 96, 114], 1.0);

        // Rocket hull
        c.fill_ellipse_rot(cx, cy, 22.0, 11.4, 0.0, INK, 1.0);
        c.fill_ellipse_rot(cx, cy, 20.4, 10.0, 0.0, shade, 1.0);
        c.fill_ellipse_rot(cx + 0.5, cy - 1.6, 18.8, 7.6, 0.0, body, 1.0);

        // Nose cone
        c.fill_triangle((cx + 12.0, cy - 8.6), (cx + 12.0, cy + 8.6), (cx + 28.5, cy), INK, 1.0);
        c.fill_triangle((cx + 12.2, cy - 7.2), (cx + 12.2, cy + 7.2), (cx + 26.2, cy), nose, 1.0);
        c.fill_capsule(cx - 13.0, cy - 7.8, cx - 13.0, cy + 7.8, 1.5, stripe, 0.92);

        // Porthole window
        c.fill_circle(cx + 2.0, cy - 0.5, 6.2, INK, 1.0);
        c.fill_circle(cx + 2.0, cy - 0.5, 5.0, [148, 160, 182], 1.0);
        c.fill_circle(cx + 2.0, cy - 0.5, 3.8, [56, 184, 246], 1.0);
        c.fill_circle(cx + 3.2, cy - 1.8, 1.4, [230, 252, 255], 0.95);
        c.draw_effects(cx + 8.0, cy - 12.0, p, INK);
        return;
    }

    // Upright rocket on launchpad (perched / sleeping)
    c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, 14.5, 2.8, 0.0, [18, 22, 40], 0.34);
    let cx = 44.0;
    let cy = FOOT_Y - 24.0 + if sleeping { 0.0 } else { (p.anim_time * 3.0).sin() * 0.6 };

    // Idle pilot flame under nozzle
    if !sleeping {
        let fl = 5.5 + (p.anim_time * 20.0).sin() * 1.8;
        c.fill_triangle((cx - 4.0, cy + 19.0), (cx + 4.0, cy + 19.0), (cx, cy + 19.0 + fl), [255, 168, 42], 0.82);
    }

    // Side fins touching launchpad
    for sign in [-1.0_f32, 1.0] {
        c.fill_triangle(
            (cx + sign * 8.0, cy + 6.0),
            (cx + sign * 18.0, FOOT_Y - 1.0),
            (cx + sign * 7.5, cy + 18.5),
            INK,
            1.0,
        );
        c.fill_triangle(
            (cx + sign * 7.6, cy + 7.5),
            (cx + sign * 16.0, FOOT_Y - 2.0),
            (cx + sign * 7.8, cy + 17.5),
            nose,
            1.0,
        );
    }

    // Nozzle
    c.fill_capsule(cx - 4.0, cy + 19.0, cx + 4.0, cy + 19.0, 2.8, INK, 1.0);
    c.fill_capsule(cx - 3.4, cy + 18.6, cx + 3.4, cy + 18.6, 1.8, [88, 96, 114], 1.0);

    // Body
    c.fill_ellipse_rot(cx, cy, 11.4, 21.0, 0.0, INK, 1.0);
    c.fill_ellipse_rot(cx, cy, 10.0, 19.6, 0.0, shade, 1.0);
    c.fill_ellipse_rot(cx - 1.5, cy, 7.6, 18.2, 0.0, body, 1.0);

    // Nose cone
    c.fill_triangle((cx - 8.6, cy - 11.0), (cx + 8.6, cy - 11.0), (cx, cy - 28.0), INK, 1.0);
    c.fill_triangle((cx - 7.2, cy - 11.2), (cx + 7.2, cy - 11.2), (cx, cy - 25.8), nose, 1.0);
    c.fill_capsule(cx - 7.8, cy + 11.5, cx + 7.8, cy + 11.5, 1.5, stripe, 0.92);

    // Porthole
    c.fill_circle(cx, cy - 2.0, 6.0, INK, 1.0);
    c.fill_circle(cx, cy - 2.0, 4.8, [148, 160, 182], 1.0);
    c.fill_circle(cx, cy - 2.0, 3.6, [56, 184, 246], 1.0);
    c.fill_circle(cx - 1.2, cy - 3.3, 1.3, [230, 252, 255], 0.95);

    c.draw_effects(cx + 8.0, cy - 22.0, p, INK);
}

/// Đĩa bay (UFO) — classic flying saucer with glass dome, mini alien silhouette, chasing lights & tractor beam.
pub fn draw_ufo(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (metal, metal_dark, beam_col, rim_glow) = match variant {
        1 => ([184, 174, 218], [108, 96, 148], [218, 124, 255], [255, 114, 218]), // Amethyst saucer
        2 => ([178, 214, 198], [94, 134, 118], [116, 255, 168], [255, 224, 86]),  // Mint retro saucer
        _ => ([198, 212, 228], [112, 128, 150], [92, 244, 255], [114, 255, 156]), // Classic chrome UFO
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged | BirdPose::Falling);
    let hover = if sleeping { 0.0 } else { (p.anim_time * 3.6).sin() * 2.6 };
    let cx = 44.0;
    let cy = if sleeping { FOOT_Y - 10.5 } else if flying { 44.0 + hover } else { FOOT_Y - 25.0 + hover };

    // Tractor beam glow underneath when hovering / perched
    if !sleeping && !flying {
        let pulse = 0.22 + 0.12 * (p.anim_time * 5.0).sin();
        c.fill_triangle(
            (cx - 7.0, cy + 5.5),
            (cx + 7.0, cy + 5.5),
            (cx - 18.0, FOOT_Y + 0.5),
            beam_col,
            pulse,
        );
        c.fill_triangle(
            (cx + 7.0, cy + 5.5),
            (cx - 18.0, FOOT_Y + 0.5),
            (cx + 18.0, FOOT_Y + 0.5),
            beam_col,
            pulse,
        );
        // Rising energy rings inside tractor beam
        for i in 0..3 {
            let phase = (p.anim_time * 0.9 + i as f32 * 0.33) % 1.0;
            let ry = FOOT_Y - phase * (FOOT_Y - (cy + 8.0));
            let rx = 14.0 * (1.0 - phase * 0.55);
            c.fill_ellipse_rot(cx, ry, rx, 1.5, 0.0, beam_col, (1.0 - phase) * 0.55);
        }
    } else if sleeping {
        c.fill_ellipse_rot(cx, FOOT_Y + 0.6, 20.0, 2.8, 0.0, [18, 22, 40], 0.34);
    }

    // Lower saucer belly
    c.fill_ellipse_rot(cx, cy + 4.8, 13.5, 5.2, 0.0, INK, 1.0);
    c.fill_ellipse_rot(cx, cy + 4.8, 12.2, 4.1, 0.0, metal_dark, 1.0);
    c.fill_ellipse_rot(cx, cy + 6.4, 6.2, 2.1, 0.0, beam_col, if sleeping { 0.25 } else { 0.85 });

    // Main wide disc
    c.fill_ellipse_rot(cx, cy + 0.5, 27.5, 8.6, 0.0, INK, 1.0);
    c.fill_ellipse_rot(cx, cy + 0.5, 26.0, 7.2, 0.0, metal_dark, 1.0);
    c.fill_ellipse_rot(cx, cy - 0.8, 24.4, 5.6, 0.0, metal, 1.0);
    c.fill_ellipse_rot(cx - 4.0, cy - 2.2, 14.0, 2.2, -0.05, [242, 248, 255], 0.65);

    // Chasing neon rim lights
    let active_idx = ((p.anim_time * 7.5) as usize) % 5;
    for i in 0..5 {
        let t = (i as f32 - 2.0) / 2.0;
        let lx = cx + t * 18.0;
        let ly = cy + 1.4 + (1.0 - t * t) * 2.2;
        let lit = !sleeping && (i == active_idx || (i + 2) % 5 == active_idx);
        let col = if lit {
            if i % 2 == 0 { rim_glow } else { beam_col }
        } else {
            [62, 74, 92]
        };
        if lit {
            c.fill_circle(lx, ly, 3.6, col, 0.32);
        }
        c.fill_circle(lx, ly, 2.1, INK, 0.9);
        c.fill_circle(lx, ly, 1.5, col, 1.0);
    }

    // Glass dome + little alien pilot inside!
    c.fill_ellipse_rot(cx, cy - 6.5, 13.4, 10.6, 0.0, INK, 1.0);
    c.fill_ellipse_rot(cx, cy - 6.5, 12.1, 9.4, 0.0, [68, 152, 198], 0.88);
    // Tiny green alien pilot silhouette
    c.fill_ellipse_rot(cx, cy - 7.8, 4.6, 5.4, 0.0, [118, 224, 108], 0.95);
    c.fill_ellipse_rot(cx - 1.8, cy - 7.5, 1.5, 2.1, -0.25, [18, 24, 28], 1.0);
    c.fill_ellipse_rot(cx + 1.8, cy - 7.5, 1.5, 2.1, 0.25, [18, 24, 28], 1.0);
    // Dome glass reflection
    c.fill_ellipse_rot(cx - 4.5, cy - 11.2, 4.2, 1.8, -0.45, [224, 250, 255], 0.85);
    c.fill_circle(cx + 5.8, cy - 10.0, 1.1, [224, 250, 255], 0.72);

    // Top antenna nub
    c.fill_capsule(cx, cy - 16.5, cx, cy - 21.5, 1.1, INK, 1.0);
    c.fill_circle(cx, cy - 22.0, 2.1, if sleeping { [110, 120, 140] } else { rim_glow }, 1.0);

    c.draw_effects(cx + 10.0, cy - 16.0, p, INK);
}

/// Người ngoài hành tinh (Alien) — big-headed extraterrestrial with glowing antennae, glossy black eyes & raygun.
pub fn draw_alien(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (skin, skin_shade, suit, neon) = match variant {
        1 => ([112, 206, 248], [68, 148, 198], [52, 58, 92], [255, 112, 212]),  // Nebula blue alien
        2 => ([188, 134, 248], [134, 82, 196], [44, 48, 76], [116, 255, 178]),  // Cosmic violet alien
        _ => ([128, 226, 98], [82, 168, 58], [54, 62, 86], [88, 244, 255]),     // Classic green Martian
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let flying = p.pose == BirdPose::Flying;
    let climbing = p.pose == BirdPose::Climbing;
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking || climbing { p.walk_phase.sin() } else { 0.0 };

    if !flying && !dragged && !climbing {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, if sleeping { 15.5 } else { 10.5 }, 2.6, 0.0, [18, 22, 38], 0.30);
    }

    if sleeping {
        let gy = FOOT_Y - 6.0;
        c.fill_ellipse_rot(38.0, gy, 11.0, 5.2, 0.0, INK, 1.0);
        c.fill_ellipse_rot(38.0, gy, 9.8, 4.1, 0.0, suit, 1.0);
        c.fill_ellipse_rot(53.0, gy - 2.2, 10.0, 8.8, 0.12, INK, 1.0);
        c.fill_ellipse_rot(53.0, gy - 2.2, 8.8, 7.6, 0.12, skin, 1.0);
        c.fill_capsule(50.0, gy - 2.5, 55.0, gy - 2.0, 0.85, INK, 1.0);
        c.draw_effects(54.0, gy - 12.0, p, INK);
        return;
    }

    let bob = if flying {
        -8.5 + (p.anim_time * 3.6).sin() * 3.2
    } else if climbing {
        (p.walk_phase * 2.0).sin() * 1.4
    } else if walking {
        -p.walk_phase.sin().abs() * 2.0
    } else if dragged {
        (p.anim_time * 14.0).sin() * 1.4
    } else {
        (p.anim_time * 2.5).sin() * 0.8
    };

    let cx = 44.0;
    let hip_y = FOOT_Y - 16.5 + bob;
    let sh_y = hip_y - 13.0;

    // Anti-gravity telekinetic aura ring when floating through space!
    if flying {
        let pulse = 0.55 + 0.3 * (p.anim_time * 7.0).sin();
        c.fill_ellipse_rot(cx - 2.0, hip_y + 15.0, 11.5, 2.8, 0.0, neon, 0.32 * pulse);
        c.fill_ellipse_rot(cx - 2.0, hip_y + 15.0, 7.2, 1.5, 0.0, [255, 255, 255], 0.45 * pulse);
    }

    // Legs
    for &(dx, s) in &[(-2.8_f32, -step), (2.8, step)] {
        let lift = s.max(0.0) * 2.6;
        let foot = if flying {
            (cx + dx - 3.5 + (p.anim_time * 4.0 + dx).sin() * 1.6, hip_y + 12.0)
        } else if climbing {
            (cx + 9.0, hip_y + 12.0 + s * 4.8)
        } else if dragged {
            (cx + dx + (p.anim_time * 15.0 + dx).sin() * 3.5, hip_y + 15.5)
        } else {
            (cx + dx + s * 6.0, FOOT_Y - 1.6 - lift)
        };
        limb(&mut c, (cx + dx, hip_y), foot, 2.3, suit, [36, 40, 58]);
        c.fill_ellipse_rot(foot.0 + 1.5, foot.1, 3.6, 2.0, 0.0, neon, 0.9);
    }

    // Slim sci-fi jumpsuit torso
    c.fill_ellipse_rot(cx, (hip_y + sh_y) * 0.5 + 1.0, 6.8, 9.2, 0.0, INK, 1.0);
    c.fill_ellipse_rot(cx, (hip_y + sh_y) * 0.5 + 1.0, 5.6, 8.0, 0.0, suit, 1.0);
    // Glowing chest emblem
    c.fill_circle(cx + 1.5, sh_y + 4.8, 2.2, neon, 0.92);
    c.fill_circle(cx + 1.5, sh_y + 4.8, 1.1, [255, 255, 255], 0.95);

    // Arms + mini raygun in front hand
    let (hand_x, hand_y) = if climbing {
        (cx + 11.5, sh_y - 8.5 + step * 5.5)
    } else {
        (cx + 10.5, sh_y + 5.5 + (p.anim_time * 3.0).sin() * 1.5)
    };
    limb(&mut c, (cx - 3.5, sh_y + 2.0), (cx - 8.5, sh_y + 9.5 - step * 3.0), 2.0, skin, skin_shade);
    limb(&mut c, (cx + 3.0, sh_y + 2.0), (hand_x, hand_y), 2.0, skin, skin_shade);
    if !climbing && !dragged {
        // Mini retro raygun
        c.fill_capsule(hand_x, hand_y - 1.0, hand_x + 7.5, hand_y - 2.2, 2.1, INK, 1.0);
        c.fill_capsule(hand_x + 0.4, hand_y - 1.0, hand_x + 7.0, hand_y - 2.1, 1.3, [196, 206, 224], 1.0);
        c.fill_circle(hand_x + 8.0, hand_y - 2.3, 1.8, neon, 0.95);
    }

    // Big classic teardrop-shaped alien head!
    let hx = cx + 1.0;
    let hy = sh_y - 11.5;

    // Two glowing antennae bobbing on top
    let ant_sway = (p.anim_time * 4.2).sin() * 2.2;
    for &(ax, dir) in &[(-5.0_f32, -1.0_f32), (5.0, 1.0)] {
        let tip = (hx + ax + dir * 3.5 + ant_sway, hy - 18.5);
        c.fill_capsule(hx + ax, hy - 9.0, tip.0, tip.1, 1.4, INK, 1.0);
        c.fill_capsule(hx + ax, hy - 9.0, tip.0, tip.1, 0.85, skin, 1.0);
        c.fill_circle(tip.0, tip.1, 3.6, neon, 0.34);
        c.fill_circle(tip.0, tip.1, 2.2, INK, 1.0);
        c.fill_circle(tip.0, tip.1, 1.6, neon, 1.0);
    }

    c.fill_ellipse_rot(hx, hy - 1.5, 13.0, 11.2, 0.0, INK, 1.0);
    c.fill_ellipse_rot(hx, hy - 1.5, 11.7, 9.9, 0.0, skin_shade, 1.0);
    c.fill_ellipse_rot(hx - 0.8, hy - 2.5, 10.2, 8.6, 0.0, skin, 1.0);
    // Chin taper
    c.fill_ellipse_rot(hx + 1.0, hy + 6.5, 6.2, 4.4, 0.0, skin, 1.0);

    // Big glossy black almond eyes
    if p.blink {
        c.fill_capsule(hx - 5.5, hy - 0.5, hx - 1.0, hy + 0.5, 0.9, INK, 1.0);
        c.fill_capsule(hx + 3.0, hy + 0.5, hx + 8.0, hy - 0.5, 0.9, INK, 1.0);
    } else {
        c.fill_ellipse_rot(hx - 2.8, hy - 0.2, 3.4, 4.8, -0.35, [14, 16, 24], 1.0);
        c.fill_ellipse_rot(hx + 5.8, hy - 0.2, 3.6, 5.0, 0.32, [14, 16, 24], 1.0);
        c.fill_circle(hx - 3.6, hy - 2.0, 1.25, [255, 255, 255], 0.95);
        c.fill_circle(hx + 5.0, hy - 2.0, 1.35, [255, 255, 255], 0.95);
        c.fill_circle(hx + 6.6, hy + 1.2, 0.65, neon, 0.75);
    }
    // Cute tiny smile
    c.fill_capsule(hx + 0.5, hy + 6.2, hx + 3.5, hy + 6.0, 0.7, [38, 72, 42], 0.85);

    c.draw_effects(hx + 8.0, hy - 14.0, p, INK);
}

/// Phi hành gia (Astronaut) — chunky white spacesuit, reflective gold visor helmet & puffing jetpack.
pub fn draw_astronaut(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (suit, shade, trim, visor, visor_hi) = match variant {
        1 => ([242, 246, 252], [192, 202, 218], [52, 186, 248], [64, 178, 232], [186, 246, 255]),  // Cyan SpaceX
        2 => ([248, 224, 138], [202, 174, 92], [52, 58, 74], [244, 162, 38], [255, 236, 148]),     // Gold Explorer
        _ => ([246, 248, 252], [194, 202, 216], [238, 114, 42], [236, 168, 36], [255, 238, 152]),  // Classic NASA orange-gold
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let flying = p.pose == BirdPose::Flying;
    let climbing = p.pose == BirdPose::Climbing;
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);
    let step = if walking || climbing { p.walk_phase.sin() } else { 0.0 };

    if !flying && !dragged && !climbing {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, if sleeping { 17.0 } else { 12.5 }, 2.8, 0.0, [18, 22, 38], 0.32);
    }

    if sleeping {
        // Floating/resting on back in low-gravity nap
        let gy = FOOT_Y - 7.5;
        c.fill_capsule(28.0, gy, 48.0, gy - 0.5, 7.2, INK, 1.0);
        c.fill_capsule(28.0, gy, 48.0, gy - 0.5, 6.0, suit, 1.0);
        c.fill_circle(56.0, gy - 3.5, 11.2, INK, 1.0);
        c.fill_circle(56.0, gy - 3.5, 10.0, suit, 1.0);
        c.fill_ellipse_rot(58.0, gy - 4.0, 6.8, 6.4, 0.1, visor, 1.0);
        c.fill_ellipse_rot(56.5, gy - 6.8, 3.6, 1.6, -0.35, visor_hi, 0.9);
        c.draw_effects(56.0, gy - 15.0, p, INK);
        return;
    }

    // Moonwalk / zero-G bouncy float!
    let bob = if flying {
        -9.0 + (p.anim_time * 3.4).sin() * 3.2
    } else if climbing {
        (p.walk_phase * 2.0).sin() * 1.4
    } else if walking {
        -p.walk_phase.sin().abs() * 3.4
    } else if dragged {
        (p.anim_time * 12.0).sin() * 1.6
    } else {
        (p.anim_time * 2.1).sin() * 1.1
    };

    let cx = 44.0;
    let hip_y = FOOT_Y - 17.0 + bob;
    let sh_y = hip_y - 13.5;

    // Jetpack backpack behind torso
    c.fill_capsule(cx - 10.5, sh_y + 1.0, cx - 10.5, hip_y - 1.5, 6.2, INK, 1.0);
    c.fill_capsule(cx - 10.5, sh_y + 1.0, cx - 10.5, hip_y - 1.5, 5.0, shade, 1.0);
    c.fill_capsule(cx - 11.2, sh_y + 1.5, cx - 11.2, hip_y - 2.5, 2.8, suit, 0.9);
    // Jetpack flame thruster when flying, walking, climbing, or dragged
    if flying || walking || climbing || dragged {
        let jlen = (if flying { 11.0 } else { 5.5 }) + (p.anim_time * 22.0).sin().abs() * 5.5;
        c.fill_triangle((cx - 14.0, hip_y + 3.5), (cx - 7.0, hip_y + 3.5), (cx - 11.5, hip_y + 3.5 + jlen), [86, 232, 255], 0.90);
        c.fill_triangle((cx - 12.2, hip_y + 3.5), (cx - 8.8, hip_y + 3.5), (cx - 11.0, hip_y + 3.5 + jlen * 0.58), [255, 255, 255], 0.96);
    }

    // Back leg + moon boot
    let (bfx, bfy) = if flying {
        (cx - 6.5 + (p.anim_time * 3.2).sin() * 1.8, hip_y + 12.0)
    } else if climbing {
        (cx + 9.0, hip_y + 12.5 - step * 4.8)
    } else if dragged {
        (cx - 4.0 + (p.anim_time * 13.0).sin() * 3.5, hip_y + 15.5)
    } else {
        let lift = (-step).max(0.0) * 3.0;
        (cx - 3.5 - step * 6.0, FOOT_Y - 2.0 - lift)
    };
    limb(&mut c, (cx - 3.0, hip_y), (bfx, bfy), 3.4, shade, shade);
    c.fill_ellipse_rot(bfx + 1.5, bfy + 0.5, 4.4, 2.5, 0.0, INK, 1.0);
    c.fill_ellipse_rot(bfx + 1.5, bfy + 0.5, 3.4, 1.8, 0.0, trim, 1.0);

    // Chunky spacesuit torso
    c.fill_ellipse_rot(cx, (hip_y + sh_y) * 0.5 + 1.0, 9.6, 10.6, 0.0, INK, 1.0);
    c.fill_ellipse_rot(cx, (hip_y + sh_y) * 0.5 + 1.0, 8.4, 9.4, 0.0, shade, 1.0);
    c.fill_ellipse_rot(cx + 0.8, (hip_y + sh_y) * 0.5 + 0.2, 7.0, 8.2, 0.0, suit, 1.0);
    // Chest control unit (life support panel)
    c.fill_capsule(cx + 1.5, sh_y + 4.0, cx + 6.0, sh_y + 4.0, 2.8, INK, 1.0);
    c.fill_capsule(cx + 1.8, sh_y + 4.0, cx + 5.7, sh_y + 4.0, 2.0, [218, 226, 238], 1.0);
    c.fill_circle(cx + 2.6, sh_y + 3.8, 0.9, [238, 66, 66], 1.0);
    c.fill_circle(cx + 5.0, sh_y + 3.8, 0.9, [66, 224, 132], 1.0);
    // Belt stripe
    c.fill_capsule(cx - 6.8, hip_y - 2.0, cx + 7.2, hip_y - 2.0, 1.4, trim, 0.95);

    // Front leg + moon boot
    let (ffx, ffy) = if flying {
        (cx + 1.0 - (p.anim_time * 3.2).sin() * 1.8, hip_y + 13.0)
    } else if climbing {
        (cx + 10.5, hip_y + 11.5 + step * 4.8)
    } else if dragged {
        (cx + 4.0 - (p.anim_time * 13.0).sin() * 3.5, hip_y + 15.5)
    } else {
        let lift = step.max(0.0) * 3.0;
        (cx + 3.5 + step * 6.0, FOOT_Y - 2.0 - lift)
    };
    limb(&mut c, (cx + 3.0, hip_y), (ffx, ffy), 3.6, suit, shade);
    c.fill_ellipse_rot(ffx + 1.5, ffy + 0.5, 4.6, 2.6, 0.0, INK, 1.0);
    c.fill_ellipse_rot(ffx + 1.5, ffy + 0.5, 3.6, 1.9, 0.0, trim, 1.0);

    // Front arm
    let hand = if climbing {
        (cx + 12.0, sh_y - 8.5 + step * 5.5)
    } else if dragged {
        (cx + 10.5, sh_y - 7.5)
    } else {
        (cx + 9.0 + step * 3.5, sh_y + 7.5)
    };
    limb(&mut c, (cx + 3.5, sh_y + 2.5), hand, 3.1, suit, shade);
    c.fill_circle(hand.0, hand.1, 2.7, trim, 1.0);

    // Iconic round astronaut helmet + reflective gold visor!
    let hx = cx + 1.2;
    let hy = sh_y - 11.0;
    c.fill_circle(hx, hy, 13.2, INK, 1.0);
    c.fill_circle(hx, hy, 12.0, shade, 1.0);
    c.fill_circle(hx - 0.8, hy - 0.8, 10.8, suit, 1.0);
    // Neck ring
    c.fill_capsule(hx - 7.5, hy + 10.2, hx + 7.5, hy + 10.2, 2.0, trim, 1.0);
    // Gold reflective visor
    c.fill_ellipse_rot(hx + 3.8, hy - 0.4, 7.6, 7.2, 0.06, INK, 1.0);
    c.fill_ellipse_rot(hx + 3.8, hy - 0.4, 6.5, 6.1, 0.06, visor, 1.0);
    c.fill_ellipse_rot(hx + 2.5, hy - 2.6, 4.2, 2.4, -0.35, visor_hi, 0.92);
    c.fill_circle(hx + 6.5, hy - 2.8, 1.15, [255, 255, 255], 0.95);
    // Helmet comm antenna
    c.fill_capsule(hx - 9.5, hy - 4.0, hx - 11.5, hy - 14.5, 1.1, INK, 1.0);
    c.fill_circle(hx - 11.5, hy - 15.0, 1.8, trim, 1.0);

    c.draw_effects(hx + 8.0, hy - 14.0, p, INK);
}

/// Robot thám hiểm (SpaceBot) — adorable Mars/Space rover bot with glowing LED eyes, radar dish & treads.
pub fn draw_space_bot(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (chassis, shade, accent, led) = match variant {
        1 => ([234, 240, 248], [166, 178, 198], [58, 142, 242], [92, 244, 255]),   // R2 white-blue
        2 => ([228, 114, 148], [168, 72, 104], [248, 212, 86], [255, 232, 128]),   // Starlight rose-gold
        _ => ([242, 186, 62], [186, 134, 34], [84, 102, 126], [108, 252, 246]),    // Classic rover gold-cyan
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let flying = p.pose == BirdPose::Flying;
    let climbing = p.pose == BirdPose::Climbing;
    let walking = matches!(p.pose, BirdPose::Walking | BirdPose::Foraging);
    let dragged = matches!(p.pose, BirdPose::Dragged | BirdPose::Falling);

    if !flying && !dragged && !climbing {
        c.fill_ellipse_rot(44.0, FOOT_Y + 0.6, 15.5, 2.7, 0.0, [18, 22, 38], 0.32);
    }

    let bob = if sleeping {
        0.0
    } else if flying {
        -11.0 + (p.anim_time * 4.2).sin() * 2.8
    } else if walking || climbing {
        (p.walk_phase * 2.0).sin().abs() * -1.4
    } else {
        (p.anim_time * 3.0).sin() * 0.7
    };

    let cx = 44.0;
    let base_y = FOOT_Y - 5.5 + bob;
    let tread_y = if flying { base_y + 1.2 } else { FOOT_Y - 4.2 };

    // Hover thruster flames under treads when flying!
    if flying {
        let jlen = 8.5 + (p.anim_time * 24.0).sin().abs() * 4.5;
        for dx in [-6.5_f32, 6.5] {
            c.fill_triangle((cx + dx - 3.2, tread_y + 3.5), (cx + dx + 3.2, tread_y + 3.5), (cx + dx, tread_y + 3.5 + jlen), led, 0.88);
            c.fill_triangle((cx + dx - 1.6, tread_y + 3.5), (cx + dx + 1.6, tread_y + 3.5), (cx + dx, tread_y + 3.5 + jlen * 0.55), [255, 255, 255], 0.96);
        }
    }

    // Tank treads / roller wheels
    c.fill_capsule(cx - 11.0, tread_y, cx + 11.0, tread_y, 5.2, INK, 1.0);
    c.fill_capsule(cx - 10.5, tread_y, cx + 10.5, tread_y, 4.0, [68, 76, 92], 1.0);
    for i in 0..3 {
        let wx = cx - 8.5 + i as f32 * 8.5;
        c.fill_circle(wx, tread_y, 2.6, [142, 154, 174], 1.0);
        let rot = if walking || climbing { p.walk_phase * 1.5 } else { 0.0 };
        c.fill_circle(wx + rot.cos() * 1.1, tread_y + rot.sin() * 1.1, 0.9, INK, 0.9);
    }

    // Rounded boxy body
    let by = base_y - 11.0;
    c.fill_ellipse_rot(cx, by, 13.8, 11.0, 0.0, INK, 1.0);
    c.fill_ellipse_rot(cx, by, 12.5, 9.8, 0.0, shade, 1.0);
    c.fill_ellipse_rot(cx - 0.6, by - 1.2, 11.2, 8.0, 0.0, chassis, 1.0);
    // Belly battery/charge bar
    c.fill_capsule(cx - 5.0, by + 3.2, cx + 5.0, by + 3.2, 2.0, INK, 0.95);
    let bars = if sleeping { 1 } else { 3 };
    for i in 0..bars {
        c.fill_circle(cx - 3.2 + i as f32 * 3.2, by + 3.2, 1.2, led, 0.95);
    }

    // Cute manipulator pincer arms
    let arm_wave = if dragged { -8.0 } else if climbing { p.walk_phase.sin() * 5.0 } else { (p.anim_time * 3.2).sin() * 2.0 };
    limb(&mut c, (cx + 9.5, by - 1.0), (cx + 16.5, by + 1.5 + arm_wave), 2.1, accent, [52, 60, 78]);
    c.fill_circle(cx + 17.5, by + 1.5 + arm_wave, 2.2, led, 0.9);

    // Head with glossy dark LED visor screen
    let hy = by - 14.5 + if sleeping { 2.5 } else { 0.0 };
    c.fill_ellipse_rot(cx + 0.5, hy, 12.6, 9.0, 0.0, INK, 1.0);
    c.fill_ellipse_rot(cx + 0.5, hy, 11.4, 7.8, 0.0, chassis, 1.0);
    // Screen face
    c.fill_ellipse_rot(cx + 2.2, hy, 8.8, 5.6, 0.0, [20, 26, 42], 1.0);

    // Expressive LED eyes!
    if sleeping || p.blink {
        c.fill_capsule(cx - 2.5, hy + 0.4, cx + 0.8, hy + 0.4, 0.9, led, 0.85);
        c.fill_capsule(cx + 4.2, hy + 0.4, cx + 7.5, hy + 0.4, 0.9, led, 0.85);
    } else if p.heart_timer > 0.0 || p.chirp_timer > 0.0 {
        // Happy ^ ^ LED eyes
        c.fill_capsule(cx - 2.5, hy + 1.0, cx - 0.8, hy - 1.4, 0.95, led, 1.0);
        c.fill_capsule(cx - 0.8, hy - 1.4, cx + 0.9, hy + 1.0, 0.95, led, 1.0);
        c.fill_capsule(cx + 4.1, hy + 1.0, cx + 5.8, hy - 1.4, 0.95, led, 1.0);
        c.fill_capsule(cx + 5.8, hy - 1.4, cx + 7.5, hy + 1.0, 0.95, led, 1.0);
    } else {
        c.fill_circle(cx - 0.8, hy, 2.3, led, 1.0);
        c.fill_circle(cx + 5.8, hy, 2.3, led, 1.0);
        c.fill_circle(cx - 1.4, hy - 0.8, 0.8, [255, 255, 255], 0.95);
        c.fill_circle(cx + 5.2, hy - 0.8, 0.8, [255, 255, 255], 0.95);
    }

    // Rotating antenna on top
    let ant_x = cx - 2.0 + (p.anim_time * 2.8).sin() * 2.4;
    c.fill_capsule(cx, hy - 8.2, ant_x, hy - 16.5, 1.2, INK, 1.0);
    c.fill_capsule(cx, hy - 8.2, ant_x, hy - 16.5, 0.65, accent, 1.0);
    let beacon_a = if sleeping { 0.3 } else { 0.65 + 0.35 * (p.anim_time * 6.0).sin() };
    c.fill_circle(ant_x, hy - 17.0, 3.6, led, beacon_a * 0.35);
    c.fill_circle(ant_x, hy - 17.0, 2.0, led, beacon_a);

    c.draw_effects(cx + 9.0, hy - 12.0, p, INK);
}

/// Vệ tinh nhân tạo (Satellite) — gold-foil orbital satellite with solar panel wings & pulsing radar dish.
pub fn draw_satellite(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (foil, foil_hi, panel, signal) = match variant {
        1 => ([198, 212, 232], [242, 248, 255], [42, 72, 168], [255, 134, 224]), // Silver-indigo probe
        2 => ([232, 152, 76], [255, 218, 134], [32, 112, 136], [128, 255, 178]), // Copper-teal explorer
        _ => ([226, 178, 52], [255, 234, 132], [36, 94, 192], [86, 242, 255]),   // Classic NASA gold foil
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged | BirdPose::Falling);
    let bob = if sleeping { 0.0 } else { (p.anim_time * 2.8).sin() * 2.4 };
    let cx = 44.0;
    let cy = if sleeping { FOOT_Y - 14.0 } else if flying { 44.0 + bob } else { FOOT_Y - 24.0 + bob };

    if !flying {
        c.fill_ellipse_rot(cx, FOOT_Y + 0.6, 15.0, 2.4, 0.0, [18, 22, 38], 0.25);
    }

    // Two wide solar panel wings gently flexing
    let wing_tilt = if sleeping { 0.0 } else { (p.anim_time * 3.0 + p.flap_phase * 0.3).sin() * 0.14 };
    for sign in [-1.0_f32, 1.0] {
        let px = cx + sign * 22.0;
        let py = cy + sign * wing_tilt * 8.0;
        // Strut arm
        c.fill_capsule(cx + sign * 8.0, cy, px - sign * 8.0, py, 1.8, INK, 1.0);
        c.fill_capsule(cx + sign * 8.0, cy, px - sign * 8.0, py, 1.0, [176, 186, 204], 1.0);
        // Solar panel rectangle (drawn via rotated rounded ellipse/capsules)
        c.fill_ellipse_rot(px, py, 12.2, 7.6, sign * wing_tilt, INK, 1.0);
        c.fill_ellipse_rot(px, py, 11.0, 6.4, sign * wing_tilt, panel, 1.0);
        // Solar cell grid lines
        for gx in [-5.5_f32, 0.0, 5.5] {
            c.fill_capsule(px + gx, py - 5.2, px + gx, py + 5.2, 0.55, [132, 192, 255], 0.72);
        }
        c.fill_capsule(px - 9.2, py, px + 9.2, py, 0.55, [132, 192, 255], 0.72);
    }

    // Gold-foil octagonal core
    c.fill_circle(cx, cy, 10.6, INK, 1.0);
    c.fill_circle(cx, cy, 9.4, foil, 1.0);
    c.fill_ellipse_rot(cx - 2.2, cy - 2.5, 5.2, 3.6, -0.4, foil_hi, 0.85);
    // Status lens
    c.fill_circle(cx + 2.0, cy - 1.0, 3.2, INK, 1.0);
    c.fill_circle(cx + 2.0, cy - 1.0, 2.2, [44, 152, 232], 1.0);
    c.fill_circle(cx + 2.6, cy - 1.7, 0.85, [255, 255, 255], 0.95);

    // Top radar dish + pulsing signal arcs
    c.fill_capsule(cx, cy - 9.5, cx + 3.0, cy - 16.5, 1.3, INK, 1.0);
    c.fill_ellipse_rot(cx + 4.5, cy - 17.5, 7.2, 3.4, 0.45, INK, 1.0);
    c.fill_ellipse_rot(cx + 4.5, cy - 17.5, 6.0, 2.4, 0.45, [232, 238, 248], 1.0);
    c.fill_circle(cx + 6.5, cy - 20.5, 1.7, signal, 1.0);

    if !sleeping {
        let wave = (p.anim_time * 2.2) % 1.0;
        let r1 = 4.0 + wave * 11.0;
        let a1 = (1.0 - wave) * 0.75;
        c.fill_circle(cx + 8.0 + wave * 6.0, cy - 22.0 - wave * 4.0, r1 * 0.25, signal, a1);
        star4(&mut c, cx + 10.0 + wave * 8.0, cy - 23.0 - wave * 5.0, 2.8 * (1.0 - wave * 0.4), signal, a1);
    }

    c.draw_effects(cx + 8.0, cy - 20.0, p, INK);
}

/// Sao chổi (Comet) — glowing cosmic comet / shooting star with sparkling stardust tail and cute starry eyes.
pub fn draw_comet(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let variant = p.palette_idx % 3;
    let (core, glow, tail_col, spark_col) = match variant {
        1 => ([255, 224, 124], [255, 134, 46], [255, 86, 52], [255, 244, 178]),   // Solar fire meteor
        2 => ([246, 182, 255], [176, 86, 248], [116, 62, 224], [255, 224, 255]),  // Nebula amethyst comet
        _ => ([218, 250, 255], [76, 212, 255], [48, 126, 238], [232, 254, 255]),  // Ice cyan comet
    };

    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged | BirdPose::Falling);
    let bob = if sleeping { 0.0 } else { (p.anim_time * 4.8).sin() * 2.4 };
    let cx = 56.0;
    let cy = if sleeping { FOOT_Y - 12.5 } else if flying { 44.0 + bob } else { FOOT_Y - 18.0 + bob };

    if !flying {
        c.fill_ellipse_rot(52.0, FOOT_Y + 0.6, 14.0, 2.5, 0.0, [18, 22, 38], 0.28);
    }

    // Shimmering stardust comet tail streaming behind!
    let tail_len = if sleeping { 18.0 } else if flying { 42.0 } else { 28.0 };
    let wave = (p.anim_time * 9.0).sin() * 2.6;
    c.fill_triangle(
        (cx - 4.0, cy - 11.5),
        (cx - 4.0, cy + 11.5),
        (cx - tail_len, cy + wave),
        tail_col,
        0.52,
    );
    c.fill_triangle(
        (cx - 2.0, cy - 7.8),
        (cx - 2.0, cy + 7.8),
        (cx - tail_len * 0.78, cy - wave * 0.5),
        glow,
        0.74,
    );
    c.fill_triangle(
        (cx, cy - 4.2),
        (cx, cy + 4.2),
        (cx - tail_len * 0.52, cy + wave * 0.25),
        core,
        0.88,
    );

    // Trailing sparkles along the tail
    if !sleeping {
        for i in 0..4 {
            let phase = (p.anim_time * 2.4 + i as f32 * 0.25) % 1.0;
            let sx = cx - 10.0 - phase * (tail_len - 4.0);
            let sy = cy + ((i as f32 * 2.3 + p.anim_time * 6.0).sin()) * (4.0 + phase * 6.0);
            star4(&mut c, sx, sy, 2.6 * (1.0 - phase * 0.5), spark_col, (1.0 - phase) * 0.92);
        }
    }

    // Outer radiant aura
    let aura_r = 16.5 + (p.anim_time * 5.0).sin() * 1.2;
    c.fill_circle(cx, cy, aura_r, glow, 0.28);

    // Comet head (starry crystalline core)
    c.fill_circle(cx, cy, 12.6, INK, 0.92);
    c.fill_circle(cx, cy, 11.4, glow, 1.0);
    c.fill_circle(cx + 0.8, cy - 0.8, 9.2, core, 0.96);
    c.fill_circle(cx + 2.5, cy - 3.2, 4.2, [255, 255, 255], 0.72);

    // Cute cosmic face on the comet head!
    if sleeping || p.blink {
        c.fill_capsule(cx - 1.8, cy + 0.5, cx + 1.2, cy + 0.5, 0.85, INK, 1.0);
        c.fill_capsule(cx + 4.5, cy + 0.5, cx + 7.5, cy + 0.5, 0.85, INK, 1.0);
    } else {
        c.fill_circle(cx - 0.3, cy + 0.2, 2.1, INK, 1.0);
        c.fill_circle(cx + 6.0, cy + 0.2, 2.1, INK, 1.0);
        c.fill_circle(cx - 0.9, cy - 0.6, 0.8, [255, 255, 255], 0.98);
        c.fill_circle(cx + 5.4, cy - 0.6, 0.8, [255, 255, 255], 0.98);
        // Rosy cosmic cheeks
        c.fill_circle(cx - 2.6, cy + 2.8, 1.5, [255, 138, 186], 0.65);
        c.fill_circle(cx + 8.0, cy + 2.8, 1.5, [255, 138, 186], 0.65);
    }

    // Little orbit halo ring around comet head
    let orb_a = p.anim_time * 3.4;
    let ox = cx + orb_a.cos() * 14.0;
    let oy = cy + orb_a.sin() * 5.0;
    if orb_a.sin() > 0.0 && !sleeping {
        let _ = PI;
        c.fill_circle(ox, oy, 2.1, spark_col, 0.95);
    }

    c.draw_effects(cx + 6.0, cy - 14.0, p, INK);
}

#[cfg(test)]
mod tests {
    use super::super::{render_bird, render_edge, render_horizontal_edge, PetKind, CANVAS_SIZE};
    use super::*;

    #[test]
    fn all_space_characters_and_edges_render_visible_pixels() {
        let mut buf = vec![0u8; (CANVAS_SIZE * CANVAS_SIZE * 4) as usize];
        for &kind in &PetKind::SPACE {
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
            assert_eq!(crate::edge::Style::for_pet(kind), crate::edge::Style::Space);
            assert!(kind.can_fly(), "{kind:?} should fly in zero-G space");
            assert!(!crate::edge::rests_on_limb(kind), "{kind:?} should not need hard climbing limbs");
        }

        let w = 640;
        let mut horiz = vec![0u8; (w * crate::edge::WIDTH * 4) as usize];
        render_horizontal_edge(&mut horiz, w, crate::edge::Style::Space, &[], true);
        assert!(horiz.chunks_exact(4).filter(|px| px[3] > 100).count() > 250);

        let h = 480;
        let mut side = vec![0u8; (crate::edge::WIDTH * h * 4) as usize];
        render_edge(&mut side, h, false, crate::edge::Style::Space, &[]);
        assert!(side.chunks_exact(4).filter(|px| px[3] > 100).count() > 200);
    }
}
