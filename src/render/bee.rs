use super::{BirdPose, Canvas, RenderParams, CANVAS_SIZE, FOOT_Y};

const INK: [u8; 3] = [38, 30, 24];
const GOLD: [u8; 3] = [250, 198, 42];
const GOLD_HI: [u8; 3] = [255, 232, 118];
const GOLD_SHADE: [u8; 3] = [218, 152, 24];
const STRIPE: [u8; 3] = [52, 38, 28];
const WING: [u8; 3] = [226, 244, 255];

pub fn draw(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged | BirdPose::Falling);
    let bob = if sleeping {
        0.0
    } else if flying {
        (p.anim_time * 10.0).sin() * 2.4
    } else {
        (p.anim_time * 4.5).sin() * 1.1
    };

    let cx = 44.0;
    let cy = if flying { 48.0 } else { FOOT_Y - 12.0 } + bob;
    let flap = if sleeping {
        -0.35
    } else {
        (p.flap_phase * 2.4 + p.anim_time * 28.0).sin() * 0.65
    };

    if !flying {
        c.fill_ellipse_rot(cx, FOOT_Y + 0.5, 10.5, 2.2, 0.0, [24, 28, 36], 0.28);
    }

    // Back translucent wing
    c.fill_ellipse_rot(cx - 5.5, cy - 10.5 + flap * 4.0, 5.2, 8.8, -0.45 + flap * 0.5, [146, 186, 214], 0.58);
    c.fill_ellipse_rot(cx - 5.5, cy - 10.5 + flap * 4.0, 4.0, 7.4, -0.45 + flap * 0.5, WING, 0.72);

    // Little stinger on the back (left side, since bee faces right)
    c.fill_triangle((cx - 17.5, cy + 1.5), (cx - 11.5, cy - 1.4), (cx - 11.5, cy + 3.8), INK, 1.0);

    // Plump oval bee body
    c.fill_ellipse_rot(cx - 1.0, cy + 1.0, 13.4, 10.2, 0.06, INK, 1.0);
    c.fill_ellipse_rot(cx - 1.0, cy + 1.0, 12.0, 8.8, 0.06, GOLD_SHADE, 1.0);
    c.fill_ellipse_rot(cx - 0.5, cy - 0.2, 11.2, 7.6, 0.06, GOLD, 1.0);
    c.fill_ellipse_rot(cx - 2.0, cy - 4.2, 6.2, 2.5, 0.02, GOLD_HI, 0.80);

    // Classic dark honeybee stripes
    for &(sx, h) in &[(-7.5, 6.8), (-2.2, 8.2), (3.0, 7.8)] {
        c.fill_capsule(cx + sx, cy - h * 0.68, cx + sx - 0.8, cy + h * 0.78, 1.75, STRIPE, 0.96);
    }

    // Little legs underneath
    for dx in [-4.0, 0.5, 4.8] {
        let kick = if flying { (p.anim_time * 12.0 + dx).sin() * 1.4 } else { 0.0 };
        c.fill_capsule(cx + dx, cy + 8.5, cx + dx - 1.2 + kick, cy + 12.2, 0.85, INK, 0.95);
    }

    // Front translucent wing (brighter, fluttering fast)
    c.fill_ellipse_rot(cx + 0.5, cy - 11.2 - flap * 4.5, 5.6, 9.4, -0.18 - flap * 0.55, [146, 186, 214], 0.65);
    c.fill_ellipse_rot(cx + 0.5, cy - 11.2 - flap * 4.5, 4.4, 8.0, -0.18 - flap * 0.55, WING, 0.82);

    // Cute round head on the right
    let hx = cx + 10.5;
    let hy = cy - 1.0;
    c.fill_circle(hx, hy, 7.4, INK, 1.0);
    c.fill_circle(hx, hy, 6.2, GOLD, 1.0);
    c.fill_circle(hx - 1.2, hy - 2.2, 2.4, GOLD_HI, 0.72);

    // Curved antennae
    for &(ax, bend) in &[(-1.5, -2.5), (2.2, 1.8)] {
        let base = (hx + ax, hy - 5.5);
        let tip = (hx + ax + bend + 2.5, hy - 11.8);
        c.fill_capsule(base.0, base.1, tip.0, tip.1, 0.75, INK, 1.0);
        c.fill_circle(tip.0, tip.1, 1.35, INK, 1.0);
    }

    // Expressive eye & blush
    let ex = hx + 2.5;
    let ey = hy - 1.0;
    if p.blink || sleeping {
        c.fill_capsule(ex - 1.6, ey, ex + 1.6, ey, 0.72, INK, 1.0);
    } else {
        c.fill_circle(ex, ey, 2.05, INK, 1.0);
        c.fill_circle(ex + 0.6, ey - 0.65, 0.72, [255, 255, 255], 1.0);
    }
    c.fill_ellipse_rot(hx + 2.2, hy + 2.6, 2.0, 1.1, 0.0, [248, 148, 152], 0.75);
    if !sleeping {
        c.fill_capsule(hx + 3.4, hy + 2.2, hx + 5.2, hy + 1.4, 0.55, INK, 0.9);
    }
}
