use super::{primate_appearance, Canvas, PetKind, RenderParams, CANVAS_SIZE, PANDA_HEAD_X, PANDA_HEAD_Y, PANDA_TORSO_X, PANDA_TORSO_Y, SIDE_CLIMB_REACH};
use std::f32::consts::PI;

type Point = (f32, f32);
type Color = [u8; 3];

const INK: Color = [55, 40, 49];

pub(super) fn render(buf: &mut [u8], p: &RenderParams) -> bool {
    if matches!(
        p.pet_kind,
        PetKind::Penguin | PetKind::PolarBear | PetKind::Snowman | PetKind::Bigfoot
            | PetKind::Reindeer | PetKind::Seal | PetKind::ArcticFox
    ) {
        let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, false);
        back_view_snow_climber(&mut c, p.pet_kind, p.walk_phase, p.palette_idx);
        return true;
    }
    if matches!(
        p.pet_kind,
        PetKind::Crab | PetKind::SeaTurtle | PetKind::Starfish
            | PetKind::HermitCrab | PetKind::Flamingo | PetKind::BeachDog
    ) {
        let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, false);
        back_view_beach_climber(&mut c, p.pet_kind, p.walk_phase, p.palette_idx);
        return true;
    }
    // On Meadow stairs and Farm barn ladders (and for all farm livestock/horses),
    // characters turn their back and walk straight up!
    let back_climb_edge = matches!(p.tree_climb, Some((crate::edge::Style::Meadow | crate::edge::Style::Farm, _)));
    let always_back_quad = matches!(p.pet_kind, PetKind::Horse | PetKind::Pig | PetKind::Cow | PetKind::Buffalo | PetKind::Sheep);
    if back_climb_edge || always_back_quad {
        let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, false);
        if matches!(p.pet_kind, PetKind::Chicken | PetKind::Rooster | PetKind::Chick) {
            back_view_poultry(&mut c, p.pet_kind, p.walk_phase);
            return true;
        }
        if always_back_quad || matches!(p.pet_kind, PetKind::Goat | PetKind::Dog | PetKind::Fox | PetKind::Cat | PetKind::Rabbit) {
            back_view_quadruped(&mut c, p.pet_kind, p.walk_phase, p.palette_idx);
            return true;
        }
    }
    let paws_left = p.tree_climb.is_some() && matches!(p.pet_kind, PetKind::Dog | PetKind::Fox | PetKind::Cat | PetKind::Rabbit);
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, p.facing_right == paws_left);
    let phase = p.walk_phase;
    match p.pet_kind {
        PetKind::Monkey | PetKind::Panda => climb_with_hands(&mut c, phase, p),
        PetKind::Spider => spider(&mut c, phase, p.blink),
        PetKind::Snake => snake(&mut c, phase, p.blink),
        PetKind::Worm => caterpillar(&mut c, phase, p.blink),
        PetKind::MonitorLizard => lizard(&mut c, phase, p.blink),
        PetKind::Chicken | PetKind::Rooster | PetKind::Chick | PetKind::TRex => {
            biped(&mut c, p.pet_kind, phase, p.blink);
        }
        PetKind::Goat => goat(&mut c, phase, p),
        PetKind::Dog | PetKind::Fox | PetKind::Cat | PetKind::Rabbit => {
            quadruped(&mut c, p.pet_kind, phase, p.blink, p.tree_climb.is_some());
        }
        _ => return false,
    }
    true
}

fn link(c: &mut Canvas<'_>, a: Point, b: Point, radius: f32, color: Color) {
    c.fill_capsule(a.0, a.1, b.0, b.1, radius, color, 1.0);
}

fn oval(c: &mut Canvas<'_>, center: Point, rx: f32, ry: f32, angle: f32, color: Color) {
    c.fill_ellipse_rot(center.0, center.1, rx, ry, angle, color, 1.0);
}

fn dot(c: &mut Canvas<'_>, center: Point, radius: f32, color: Color) {
    c.fill_circle(center.0, center.1, radius, color, 1.0);
}

fn limb(c: &mut Canvas<'_>, root: Point, bend: Point, tip: Point, radius: f32, fur: Color, paw: Color) {
    link(c, root, bend, radius + 0.95, INK);
    link(c, bend, tip, radius * 0.73 + 0.9, INK);
    link(c, root, bend, radius, fur);
    link(c, bend, tip, radius * 0.73, fur);
    oval(c, tip, radius + 0.9, radius * 0.66 + 0.55, -0.2, INK);
    oval(c, tip, radius, radius * 0.56, -0.2, paw);
}

fn eye(c: &mut Canvas<'_>, (x, y): Point, radius: f32, blink: bool) {
    if blink {
        link(c, (x - radius, y), (x + radius, y - 0.25), 0.63, INK);
    } else {
        dot(c, (x, y), radius, INK);
        dot(c, (x - radius * 0.24, y - radius * 0.38), radius * 0.32, [255, 246, 217]);
    }
}

fn climb_with_hands(c: &mut Canvas<'_>, phase: f32, p: &RenderParams) {
    // Draw a right-facing profile, with the window edge to the right.
    let panda = p.pet_kind == PetKind::Panda;
    let (species, colors) = primate_appearance(p.primate_variant);
    let [fur, highlight, skin] = if panda {
        [[250, 244, 232], [71, 68, 85], [50, 47, 64]]
    } else {
        colors
    };
    let edge_x = CANVAS_SIZE as f32 * 0.5 + SIDE_CLIMB_REACH as f32
        - if p.facing_right { 0.0 } else { 1.0 };
    let width = species.body_width();
    let sway = phase.sin() * 0.9;
    let x = if panda { 47.0 + sway } else { 41.0 + sway };
    let y = 52.0 + (phase * 2.0).cos() * 1.2;
    let head = if panda { (x - 0.8, y - 14.5) } else { (x + 5.8, y - 14.5) };
    let tail_scale = species.tail_scale();
    if panda {
        dot(c, (x - 9.0, y + 8.0), 3.25, INK);
    } else if tail_scale > 0.0 {
        let tail = [(x - 4.0, y + 9.0), (x - 14.0 * tail_scale, y + 14.0),
            (x - 19.0 * tail_scale, y + 9.5 + sway * 2.0), (x - 16.0 * tail_scale, y + 5.0)];
        for (radius, color) in [(2.75, INK), (1.65, highlight)] {
            for pair in tail.windows(2) {
                link(c, pair[0], pair[1], radius, color);
            }
        }
    }

    let draw_limbs = |c: &mut Canvas<'_>, near: bool| {
        let side = if near { 1.0 } else { -1.0 };
        let stride = phase.sin() * side;
        let reach = phase.cos() * side;
        let coat = if panda { skin } else if near { highlight } else { fur };
        let shoulder = (x + side * 3.0, y - 6.2);
        let palm = (edge_x - 3.0 - reach.max(0.0) * 4.0, y - 10.0 - stride * 10.0);
        let elbow = ((shoulder.0 + palm.0) * 0.5 - 1.2, (shoulder.1 + palm.1) * 0.5 + 6.0);
        limb(c, shoulder, elbow, palm, if panda { 3.8 } else { 2.7 }, coat, skin);
        for offset in [-1.25, 1.0] {
            link(c, (palm.0, palm.1 + offset), (palm.0 + 3.0, palm.1 + offset - 0.65), 0.65, skin);
        }

        let hip = (x - 2.0 + side * 2.2, y + 5.3);
        let toe = (edge_x - 1.5 - (-reach).max(0.0) * 4.0, y + if panda { 8.2 + stride * 3.2 } else { 15.0 + stride * 6.3 });
        let knee = ((hip.0 + toe.0) * 0.5 + 2.5, y + 6.3 + stride * if panda { 1.5 } else { 3.6 });
        limb(c, hip, knee, toe, if panda { 4.2 } else { 2.9 }, coat, skin);
    };

    draw_limbs(c, false);
    let body = if panda { (PANDA_TORSO_Y, PANDA_TORSO_X * 0.78) } else { (8.9 * width, 12.0) };
    oval(c, (x, y), body.0, body.1, 0.32, INK);
    oval(c, (x, y), body.0 - 1.3, body.1 - 1.2, 0.32, fur);
    oval(c, (x + 4.8, y + 0.4), 3.25, 7.2, 0.32, highlight);
    if panda {
        for (dx, dy, radius) in [(-9.2, -9.3, 5.45), (5.0, -10.3, 4.35)] {
            let ear = (head.0 + dx, head.1 + dy);
            dot(c, ear, radius, INK);
            dot(c, ear, radius * 0.58, highlight);
        }
        oval(c, head, PANDA_HEAD_X - 1.6, PANDA_HEAD_Y, 0.16, INK);
        oval(c, head, PANDA_HEAD_X - 2.9, PANDA_HEAD_Y - 1.3, 0.16, fur);
        oval(c, (head.0 + 3.1, head.1 - 1.35), 3.5, 4.0, -0.32, INK);
        dot(c, (head.0 + 4.0, head.1 - 1.4), 1.25, if p.blink { highlight } else { fur });
        oval(c, (head.0 + 8.7, head.1 + 3.7), 3.9, 2.95, 0.2, fur);
        dot(c, (head.0 + 11.1, head.1 + 2.8), 1.2, INK);
    } else {
        oval(c, head, 9.7, 9.25, 0.16, INK);
        oval(c, head, 8.55, 8.0, 0.16, highlight);
        let ear = (head.0 - 6.1, head.1 + 0.15);
        dot(c, ear, 3.35 * species.ear_scale(), INK);
        dot(c, ear, 2.2 * species.ear_scale(), skin);
        oval(c, (head.0 + 4.3, head.1 + 0.8), 5.25, 6.25, -0.22, skin);
        oval(c, (head.0 + 8.0, head.1 + 3.25), 4.2, 3.25, 0.13, INK);
        oval(c, (head.0 + 7.9, head.1 + 3.1), 3.2, 2.35, 0.13, skin);
        eye(c, (head.0 + 5.1, head.1 - 1.65), 1.5, p.blink);
        dot(c, (head.0 + 10.05, head.1 + 2.15), 0.68, INK);
    }
    draw_limbs(c, true);
}

fn spider(c: &mut Canvas<'_>, phase: f32, blink: bool) {
    let plum = [100, 68, 139];
    let lilac = [174, 126, 192];
    let x = 43.0 + (phase * 2.0).sin() * 1.25;
    for side in [-1.0, 1.0] {
        for i in 0..4 {
            let t = phase + i as f32 * 1.62 + side * 0.65;
            let swing = t.sin();
            let y = 36.5 + i as f32 * 7.7;
            let root = (x + side * 4.1, 42.6 + i as f32 * 4.45);
            let knee = (x + side * (15.5 + t.cos() * 3.2), y - 3.4 + swing * 3.4);
            let tip = (x + side * (23.4 - t.cos().max(0.0) * 4.4), y + swing * 6.15);
            limb(c, root, knee, tip, 1.26, plum, lilac);
            dot(c, knee, 1.04, lilac);
        }
    }
    oval(c, (x + 1.1, 56.7), 11.3, 13.5, -0.12, INK);
    oval(c, (x + 1.1, 56.7), 10.0, 12.2, -0.12, plum);
    oval(c, (x - 1.9, 53.8), 4.45, 6.3, -0.28, lilac);
    oval(c, (x + 1.9, 54.8), 1.75, 3.5, 0.32, [242, 176, 100]);
    oval(c, (x - 0.8, 42.4), 9.15, 8.1, 0.02, INK);
    oval(c, (x - 0.8, 42.4), 8.0, 7.05, 0.02, lilac);
    eye(c, (x - 4.2, 40.7), 2.56, blink);
    eye(c, (x + 2.5, 40.0), 2.30, blink);
}

fn snake(c: &mut Canvas<'_>, phase: f32, blink: bool) {
    let green = [48, 146, 113];
    let gold = [247, 211, 133];
    let mut spine = [(0.0, 0.0); 24];
    for (i, pt) in spine.iter_mut().enumerate() {
        let t = i as f32 / 23.0;
        *pt = (37.0 + (t * 9.1 - phase).sin() * (5.1 + 7.1 * t), 26.0 + 54.0 * t);
    }
    for (outline, color) in [(1.15, INK), (0.0, green)] {
        for (i, pair) in spine.windows(2).enumerate() {
            link(c, pair[0], pair[1], (6.6 - i as f32 * 0.235).max(1.0) + outline, color);
        }
    }
    for (i, &(x, y)) in spine.iter().enumerate().skip(3).step_by(4) {
        let radius = 2.55 - i as f32 * 0.06;
        oval(c, (x - radius * 0.55, y + 1.4), radius, 1.15, 0.22, gold);
    }
    let (x, y) = spine[0];
    oval(c, (x - 1.3, y - 3.1), 10.75, 8.15, -0.28, INK);
    oval(c, (x - 1.3, y - 3.1), 9.45, 6.9, -0.28, [91, 184, 128]);
    oval(c, (x - 4.1, y - 0.4), 5.0, 3.35, -0.1, gold);
    eye(c, (x - 3.6, y - 4.1), 2.3, blink);
    dot(c, (x - 8.2, y - 0.8), 0.58, INK);
}

fn caterpillar(c: &mut Canvas<'_>, phase: f32, blink: bool) {
    let inch = (phase.sin() * 0.5 + 0.5).powi(2);
    for i in (0..8).rev() {
        let t = i as f32 / 7.0;
        let bulge = (t * PI).sin() * inch;
        let x = 36.2 + bulge * 17.9;
        let y = 31.1 + t * (48.0 - inch * 9.1);
        let radius = 5.7 - t * 2.1;
        if i > 0 {
            link(c, (x, y + 0.85), (30.2, y + 2.08), 1.05, [102, 129, 61]);
        }
        dot(c, (x, y), radius + 0.85, INK);
        dot(c, (x, y), radius, if i % 2 == 0 { [144, 190, 87] } else { [115, 160, 74] });
        dot(c, (x + 1.3, y - 1.45), radius * 0.28, [202, 215, 115]);
    }
    for dx in [-2.95, 2.95] {
        link(c, (36.2 + dx, 27.9), (36.2 + dx * 1.55, 23.1), 0.75, INK);
        dot(c, (36.2 + dx * 1.55, 23.1), 1.1, [202, 215, 115]);
    }
    eye(c, (34.4, 30.5), 1.35, blink);
    eye(c, (38.3, 30.25), 1.12, blink);
}

fn lizard(c: &mut Canvas<'_>, phase: f32, blink: bool) {
    let olive = [115, 143, 71];
    let light = [237, 203, 122];
    let x = 43.5 + phase.sin() * 2.2;
    let tail = [(x + 2.0, 60.0), (x + 7.5, 69.0), (x + phase.sin() * 7.1, 78.0), (x + phase.cos() * 7.8, 83.5)];
    for (inset, color) in [(0.0, INK), (1.0, [77, 107, 61])] {
        for (i, pair) in tail.windows(2).enumerate() {
            link(c, pair[0], pair[1], 3.8 - i as f32 * 1.05 - inset, color);
        }
    }
    for (y, diagonal) in [(46.0, 1.0), (60.0, -1.0)] {
        for side in [-1.0, 1.0] {
            let swing = phase.sin() * side * diagonal;
            let anchor = (x + side * 5.9, y);
            let elbow = (x + side * 13.0, y + 3.45 + swing * 3.1);
            let toe = (x + side * 19.0 - side * swing.max(0.0) * 5.2, y - 3.1 + swing * 6.3);
            limb(c, anchor, elbow, toe, 1.77, olive, light);
            for offset in [-1.5, 0.75] {
                link(c, toe, (toe.0 + side * 2.5, toe.1 - 2.9 + offset), 0.53, light);
            }
        }
    }
    oval(c, (x, 53.6), 8.3, 15.15, -0.18, INK);
    oval(c, (x, 53.6), 7.0, 13.8, -0.18, olive);
    for (dx, dy) in [(-3.4, -4.2), (2.8, -6.1), (-2.1, 2.3), (3.1, 4.3), (-0.5, 8.0)] {
        dot(c, (x + dx, 53.5 + dy), 1.12, light);
    }
    oval(c, (x - 3.1, 36.8), 7.95, 9.8, -0.33, INK);
    oval(c, (x - 3.1, 36.8), 6.65, 8.5, -0.33, olive);
    oval(c, (x - 6.9, 31.1), 4.25, 4.15, -0.2, light);
    eye(c, (x - 5.8, 35.3), 1.7, blink);
}

fn biped(c: &mut Canvas<'_>, kind: PetKind, phase: f32, blink: bool) {
    let (body, back, head_color, accent) = match kind {
        PetKind::TRex => ([89, 153, 95], [48, 108, 76], [135, 186, 110], [247, 211, 127]),
        PetKind::Rooster => ([176, 89, 48], [51, 114, 94], [230, 139, 60], [215, 55, 65]),
        PetKind::Chick => ([255, 204, 83], [214, 144, 49], [255, 228, 133], [238, 143, 54]),
        _ => ([243, 210, 165], [182, 134, 99], [252, 227, 188], [210, 68, 69]),
    };
    let rex = kind == PetKind::TRex;
    let chick = kind == PetKind::Chick;
    let brace = -(phase * 2.0).cos() * 1.9;
    let (x, y) = (44.9 + phase.cos() * 1.75, 53.7 + brace);
    let tail = (x + if rex { 17.7 } else { 14.2 }, y + if rex { 19.3 } else { 8.3 });
    if !chick {
        link(c, (x + 3.3, y + 1.7), tail, if rex { 4.45 } else { 4.0 }, INK);
        link(c, (x + 3.3, y + 1.7), tail, if rex { 3.35 } else { 2.85 }, back);
        if !rex {
            link(c, (x + 6.0, y + 4.3), (tail.0 - 3.6, tail.1 + 6.4), 3.0, back);
        }
    }
    for side in [-1.0, 1.0] {
        let swing = phase.sin() * side;
        let hip = (x + side * 4.5, y + 5.8);
        let knee = (x + side * 7.55, y + 10.1 + swing * 3.25);
        let toe = (33.4 + side * 4.9, y + 11.0 - swing * 7.7);
        limb(c, hip, knee, toe, if rex { 3.45 } else { 2.05 }, body, accent);
        for dy in [-1.3, 1.4] {
            link(c, toe, (toe.0 - 2.95, toe.1 + dy), 0.68, accent);
        }
    }
    let body_width = if chick { 9.3 } else { 11.8 };
    oval(c, (x, y), body_width, 12.5, -0.27, INK);
    oval(c, (x, y), body_width - 1.2, 11.3, -0.27, body);
    if rex {
        let reach = (phase + 0.8).sin() * 2.3;
        limb(c, (x - 6.5, y - 4.0), (x - 10.4, y - 4.4), (x - 12.4, y - 8.0 + reach), 1.55, body, accent);
        oval(c, (x - 6.4, y - 14.0), 12.15, 8.65, 0.24, INK);
        oval(c, (x - 6.4, y - 14.0), 10.9, 7.45, 0.24, head_color);
        oval(c, (x - 13.4, y - 12.0), 5.5, 3.95, 0.2, INK);
        oval(c, (x - 13.4, y - 12.0), 4.45, 2.95, 0.2, accent);
        eye(c, (x - 7.4, y - 16.9), 2.25, blink);
    } else {
        let flutter = phase.cos() * if chick { 0.88 } else { 0.67 };
        oval(c, (x + 7.8, y - 0.2), 7.55, 4.4, -0.65 + flutter, INK);
        oval(c, (x + 7.8, y - 0.2), 6.45, 3.3, -0.65 + flutter, back);
        let head = (x - 5.1, y - if chick { 11.0 } else { 15.4 });
        if !chick {
            for (dx, dy, r) in [(-2.5, -7.9, 2.7), (1.5, -8.9, if kind == PetKind::Rooster { 3.8 } else { 2.75 })] {
                dot(c, (head.0 + dx, head.1 + dy), r + 0.7, INK);
                dot(c, (head.0 + dx, head.1 + dy), r, accent);
            }
        }
        oval(c, head, 8.35, 8.1, -0.08, INK);
        oval(c, head, 7.15, 6.95, -0.08, head_color);
        c.fill_triangle((head.0 - 6.0, head.1 - 1.3), (head.0 - 12.1, head.1 + 0.65),
            (head.0 - 6.0, head.1 + 3.25), [232, 143, 49], 1.0);
        eye(c, (head.0 - 3.6, head.1 - 1.5), 1.85, blink);
    }
}

fn quadruped(c: &mut Canvas<'_>, kind: PetKind, phase: f32, blink: bool, tree: bool) {
    let (fur, shade, pale, paw) = match kind {
        PetKind::Dog => ([218, 133, 68], [166, 89, 54], [255, 234, 196], [255, 234, 196]),
        PetKind::Fox => ([215, 101, 50], [163, 70, 48], [255, 233, 198], [95, 57, 51]),
        PetKind::Cat => ([233, 143, 80], [172, 80, 49], [255, 237, 204], [255, 237, 204]),
        PetKind::Rabbit => ([255, 242, 229], [202, 173, 199], [246, 162, 188], [255, 249, 230]),
        PetKind::Panda => ([255, 247, 230], [218, 205, 215], [255, 249, 234], [61, 54, 72]),
        _ => ([240, 214, 175], [171, 121, 93], [255, 235, 196], [99, 66, 58]),
    };
    let panda = kind == PetKind::Panda;
    let rabbit = kind == PetKind::Rabbit;
    let fox = kind == PetKind::Fox;
    let cat = kind == PetKind::Cat;
    let dog = kind == PetKind::Dog;
    let push = if rabbit { phase.sin().max(0.0).powi(3) * 6.0 } else { 0.0 };
    let x = 45.6 + phase.cos() * if panda { 2.7 } else { 1.45 };
    let y = 53.2 - push + phase.cos() * 1.65;
    let tail_root = (x + 4.6, y + 11.5);
    if fox {
        let tail = (x + 15.0 + phase.cos() * 2.3, y + 17.7);
        oval(c, tail, 7.4, 12.35, -0.65, INK);
        oval(c, tail, 6.3, 11.1, -0.65, fur);
        oval(c, (tail.0 + 3.2, tail.1 + 4.8), 4.6, 5.7, -0.53, pale);
    } else if cat {
        let tail = [(tail_root.0, tail_root.1), (x + 14.5, y + 16.8),
            (x + 22.2 + phase.sin() * 3.0, y + 14.4), (x + 23.7 + phase.sin() * 3.0, y + 9.45)];
        for (r, color) in [(2.8, INK), (1.67, fur)] {
            for pair in tail.windows(2) {
                link(c, pair[0], pair[1], r, color);
            }
        }
        dot(c, tail[3], 1.88, shade);
    } else if dog {
        let (tx, ty) = (x + 11.8, y + 10.9 + phase.cos() * 1.5);
        oval(c, (tx, ty), 5.85, 6.5, 0.23, INK);
        oval(c, (tx, ty), 4.65, 5.32, 0.23, fur);
        oval(c, (tx - 0.95, ty + 0.85), 2.35, 2.8, 0.18, shade);
        dot(c, (tx + 2.4, ty - 2.55), 1.3, pale);
    } else {
        let radius = if rabbit { 5.0 } else { 3.05 };
        dot(c, tail_root, radius + 0.88, INK);
        dot(c, tail_root, radius, fur);
    }

    for (front, y_offset) in [(false, 9.5), (true, -7.3)] {
        for side in [-1.0, 1.0] {
            let offset = if front { 0.0 } else { PI };
            let side_offset = if side < 0.0 { PI } else { 0.0 };
            let base_phase = if rabbit { phase + if front { 0.32 } else { -0.52 } } else { phase + offset + side_offset };
            let reach = base_phase.sin();
            let start = (x + side * 5.7, y + y_offset);
            let contact_x = if tree { 24.0 } else { 30.1 };
            let toe = (contact_x + (side + 1.0) * if tree { 0.85 } else { 5.1 } + reach.max(0.0) * if cat { 4.8 } else { 2.4 },
                y + y_offset - if front { 7.8 } else { -6.4 } + reach * if panda { 5.8 } else { 6.2 });
            let bend = (start.0 + if rabbit && !front { 4.9 } else { side * 2.8 },
                (start.1 + toe.1) * 0.5 + if front { 1.3 } else { 3.6 });
            limb(c, start, bend, toe, if panda { 3.3 } else { 2.48 },
                if panda { paw } else if side < 0.0 { shade } else { fur }, paw);
            if cat && front && reach < -0.2 {
                link(c, (toe.0 - 1.0, toe.1 - 0.45), (toe.0 - 1.8, toe.1 - 2.35), 0.46, INK);
            }
        }
    }

    let body_width = if panda { 13.9 } else if rabbit { 11.8 } else { 9.7 };
    oval(c, (x, y), body_width, 14.65, -0.30, INK);
    oval(c, (x, y), body_width - 1.25, 13.3, -0.30, fur);
    oval(c, (x - 3.0, y - 0.6), body_width - 4.0, 9.15, -0.30, if panda { shade } else { pale });
    if cat {
        for dy in [-3.6, 1.7, 6.7] {
            link(c, (x + 6.9, y + dy), (x + 3.45, y + dy - 1.15), 0.92, shade);
        }
    }
    let head = (x - 6.0, y - if panda { 14.65 } else { 15.7 });
    if panda {
        for dx in [-7.6, 7.5] {
            dot(c, (head.0 + dx, head.1 - 8.15), 4.6, INK);
            dot(c, (head.0 + dx, head.1 - 8.65), 2.5, [93, 79, 97]);
        }
    } else if rabbit {
        for (dx, angle) in [(-3.5, -0.33), (3.05, 0.24)] {
            let center = (head.0 + dx + phase.sin() * 1.75, head.1 - 13.35);
            oval(c, center, 3.6, 8.3, angle, INK);
            oval(c, center, 2.55, 7.3, angle, fur);
            oval(c, (center.0, center.1 - 0.75), 1.14, 5.05, angle, pale);
        }
    } else {
        for (dx, bend) in [(-5.6, -2.6), (4.45, 2.55)] {
            let x = head.0 + dx;
            let tip = (x + bend, head.1 - if fox { 14.4 } else { 12.25 });
            c.fill_triangle((x - 3.7, head.1 - 3.4), tip, (x + 4.1, head.1 - 4.1), INK, 1.0);
            c.fill_triangle((x - 2.2, head.1 - 4.5), (tip.0, tip.1 + 2.7), (x + 2.6, head.1 - 5.0),
                if fox || cat { [219, 141, 129] } else { shade }, 1.0);
        }
    }
    oval(c, head, if panda { 11.2 } else { 9.8 }, if panda { 9.25 } else { 8.75 }, -0.12, INK);
    oval(c, head, if panda { 9.9 } else { 8.55 }, if panda { 8.0 } else { 7.55 }, -0.12, fur);
    let muzzle = (head.0 - if fox { 5.5 } else { 3.35 }, head.1 + 2.5);
    oval(c, muzzle, if fox { 6.7 } else { 5.55 }, 3.9, -0.17, if rabbit { fur } else { pale });
    dot(c, (muzzle.0 - 3.25, muzzle.1), if fox { 1.32 } else { 1.12 }, INK);
    if panda {
        for dx in [-4.6, 4.0] {
            oval(c, (head.0 + dx, head.1 - 1.5), 3.46, 3.65, dx * 0.06, INK);
            if !blink {
                dot(c, (head.0 + dx - 0.4, head.1 - 2.0), 0.86, pale);
            }
        }
    } else {
        eye(c, (head.0 - 2.8, head.1 - 1.9), if cat { 2.2 } else { 1.8 }, blink);
        if cat {
            for dy in [-1.0, 1.35] {
                link(c, (muzzle.0 - 2.6, muzzle.1 + dy), (muzzle.0 - 9.0, muzzle.1 + dy * 1.5), 0.5, shade);
            }
        }
    }
}

// During stance the hoof stays planted. During recovery it folds back from the surface.
fn hoof(phase: f32, height: f32) -> Point {
    let a = phase.rem_euclid(2.0 * PI);
    let stance = 3.55;
    let lift = ((a - stance) / (2.0 * PI - stance)).max(0.0);
    let slide = a - 2.0 * PI * lift * lift * (3.0 - 2.0 * lift);
    (63.0 - 5.5 * (PI * lift).sin(), height + 4.0 * (slide - stance * 0.5))
}

fn goat(c: &mut Canvas<'_>, phase: f32, p: &RenderParams) {
    let fur = [241, 215, 177];
    let cream = [255, 239, 203];
    let tan = [178, 127, 97];
    let rock = (phase * 2.0).cos();
    let hip = (39.0 + 1.4 * rock, 59.0 + phase.sin());
    let shoulder = (48.0 - rock, 40.0 + 0.8 * phase.cos());
    let head = (46.0 - rock, 25.0 + phase.sin() * 1.2);
    let tail = (hip.0 - 10.5, hip.1 - 1.0 + 2.0 * phase.cos());
    for (radius, col) in [(3.6, INK), (2.3, tan)] {
        link(c, hip, tail, radius, col);
        link(c, tail, (tail.0 - 2.0, tail.1 - 4.0), radius * 0.8, col);
    }
    for near in [false, true] {
        if near {
            for (r, color) in [(6.4, INK), (5.1, cream)] {
                link(c, shoulder, head, r, color);
            }
            oval(c, (43.0,49.0), 11.7, 18.1, 0.41, INK);
            oval(c, (43.0,49.0), 10.4, 16.9, 0.41, fur);
            oval(c, (38.4,48.0), 4.4, 8.7, 0.41, tan);
            oval(c, (47.0,49.5), 3.5, 11.5, 0.39, cream);
        }
        for front in [false, true] {
            let cycle = phase + if near == front { 0.0 } else { PI };
            let mut toe = hoof(cycle, if front { 37.0 } else { 64.0 });
            if !near { toe.0 -= 0.7; toe.1 -= 1.5; }
            if let Some((style, top)) = p.tree_climb {
                toe.0 += crate::edge::stem(style, top + 47.0) - crate::edge::stem(style, top + toe.1);
            }
            let joint = if front { shoulder } else { hip };
            let root = (joint.0 + if near { -2.0 } else { 2.0 }, joint.1);
            let curl = (63.0 - toe.0) * 0.6;
            let knee = if front {
                (root.0 + 6.0 - curl, (root.1 + toe.1) * 0.5 + 4.8)
            } else {
                (root.0 + 10.0, (root.1 + toe.1) * 0.5 - 5.0 - curl)
            };
            let coat = if near { fur } else { tan };
            limb(c, root, knee, toe, if front { 2.3 } else { 2.65 }, coat, INK);
            oval(c, toe, 2.05, 3.0, -0.18, INK);
            link(c, (toe.0, toe.1), (toe.0 + 1.8, toe.1 - 0.4), 0.44, tan);
        }
    }
    super::goat_head(c, head.0, head.1, -0.08, p.blink);
    if !p.blink { eye(c, (head.0 + 1.3, head.1 - 2.0), 1.9, false); }
}

/// Back-view straight-up walking animation for 4-legged meadow animals climbing stairs!
fn back_view_quadruped(c: &mut Canvas<'_>, kind: PetKind, phase: f32, palette_idx: usize) {
    let (coat, shade, accent, hoof) = match kind {
        PetKind::Horse => match palette_idx % 4 {
            1 => ([242, 240, 236], [200, 198, 196], [216, 212, 206], [84, 78, 76]),
            2 => ([92, 58, 40], [62, 38, 26], [34, 24, 22], [38, 32, 30]),
            3 => ([226, 178, 102], [186, 136, 68], [248, 236, 198], [68, 54, 44]),
            _ => ([168, 96, 56], [126, 68, 38], [58, 36, 26], [52, 42, 38]),
        },
        PetKind::Goat => ([242, 234, 216], [198, 186, 166], [142, 124, 102], [74, 62, 54]),
        PetKind::Dog => ([218, 133, 68], [166, 89, 54], [255, 234, 196], [255, 234, 196]),
        PetKind::Fox => ([215, 101, 50], [163, 70, 48], [255, 233, 198], [72, 48, 44]),
        PetKind::Cat => ([233, 143, 80], [172, 80, 49], [255, 237, 204], [255, 237, 204]),
        PetKind::Rabbit => ([252, 242, 232], [208, 184, 202], [246, 162, 188], [255, 249, 236]),
        PetKind::Pig => ([248, 178, 188], [222, 138, 154], [252, 152, 168], [92, 62, 68]),
        PetKind::Cow => ([248, 246, 240], [212, 208, 200], [48, 44, 52], [48, 44, 52]),
        PetKind::Buffalo => ([78, 80, 92], [54, 56, 66], [118, 116, 124], [44, 34, 32]),
        PetKind::Sheep => if palette_idx % 2 == 1 {
            ([58, 56, 66], [38, 36, 46], [86, 84, 98], [44, 34, 32])
        } else {
            ([248, 244, 234], [212, 206, 194], [64, 58, 66], [44, 34, 32])
        },
        _ => ([218, 133, 68], [166, 89, 54], [255, 234, 196], [74, 62, 54]),
    };

    let stride = phase.sin();
    let sway = stride * 1.4;
    let cx = 44.0 + sway;
    let body_y = 54.0 + (phase * 2.0).cos() * 1.3;
    let is_horse = kind == PetKind::Horse;
    let body_rx = if is_horse { 11.2 } else if kind == PetKind::Rabbit { 11.5 } else { 10.2 };
    let body_ry = if is_horse { 13.8 } else { 12.2 };

    // Front paws/hooves peeking up above shoulders reaching for the next step!
    for side in [-1.0_f32, 1.0] {
        let lift = (stride * side).max(0.0) * 6.5;
        let fx = cx + side * (body_rx - 2.2);
        let fy = body_y - body_ry + 1.5 - lift;
        link(c, (fx, body_y - 4.0), (fx + side * 0.8, fy), 3.1, INK);
        link(c, (fx, body_y - 4.0), (fx + side * 0.8, fy), 2.0, shade);
        oval(c, (fx + side * 0.8, fy - 0.5), 2.3, 1.8, 0.0, hoof);
    }

    // Back of head + symmetrical ears/horns
    let head_y = body_y - body_ry - if is_horse { 6.0 } else { 4.2 };
    let head_rx = if is_horse { 7.6 } else { 8.8 };
    let head_ry = if is_horse { 8.4 } else { 7.8 };
    match kind {
        PetKind::Rabbit => {
            for side in [-1.0_f32, 1.0] {
                let ex = cx + side * 4.2;
                let ey = head_y - 10.5;
                oval(c, (ex, ey), 3.3, 8.2, side * 0.16, INK);
                oval(c, (ex, ey), 2.2, 7.0, side * 0.16, coat);
                oval(c, (ex, ey + 0.5), 1.0, 4.6, side * 0.16, accent);
            }
        }
        PetKind::Goat => {
            for side in [-1.0_f32, 1.0] {
                link(c, (cx + side * 4.2, head_y - 5.0), (cx + side * 8.5, head_y - 12.0), 2.6, INK);
                link(c, (cx + side * 4.2, head_y - 5.0), (cx + side * 8.5, head_y - 12.0), 1.6, accent);
                oval(c, (cx + side * 8.5, head_y - 1.5), 3.8, 2.0, side * 0.25, INK);
                oval(c, (cx + side * 8.5, head_y - 1.5), 2.7, 1.2, side * 0.25, coat);
            }
        }
        PetKind::Dog => {
            for side in [-1.0_f32, 1.0] {
                oval(c, (cx + side * 8.8, head_y + 1.5), 3.6, 6.2, side * 0.22, INK);
                oval(c, (cx + side * 8.8, head_y + 1.5), 2.5, 5.0, side * 0.22, shade);
            }
        }
        _ => {
            for side in [-1.0_f32, 1.0] {
                let ex = cx + side * (head_rx - 2.2);
                let tip = (ex + side * 2.2, head_y - head_ry - 5.5);
                c.fill_triangle((ex - side * 2.5, head_y - 3.5), tip, (ex + side * 2.8, head_y - 4.0), INK, 1.0);
                c.fill_triangle((ex - side * 1.4, head_y - 4.2), (tip.0, tip.1 + 2.2), (ex + side * 1.6, head_y - 4.6), shade, 1.0);
            }
        }
    }
    oval(c, (cx, head_y), head_rx + 1.2, head_ry + 1.2, 0.0, INK);
    oval(c, (cx, head_y), head_rx, head_ry, 0.0, coat);
    if is_horse {
        link(c, (cx, head_y - 3.0), (cx + sway * 0.4, body_y - 5.0), 3.8, INK);
        link(c, (cx, head_y - 3.0), (cx + sway * 0.4, body_y - 5.0), 2.6, accent);
    }

    // Symmetrical hind legs stepping alternately straight up!
    for side in [-1.0_f32, 1.0] {
        let step_up = (-stride * side).max(0.0) * 7.5;
        let lx = cx + side * (body_rx - 3.4);
        let ly = body_y + body_ry + 6.5 - step_up;
        link(c, (lx, body_y + 4.0), (lx, ly), 3.5, INK);
        link(c, (lx, body_y + 4.0), (lx, ly), 2.35, shade);
        oval(c, (lx, ly + 0.8), 2.8, 2.0, 0.0, INK);
        oval(c, (lx, ly + 0.8), 1.9, 1.2, 0.0, hoof);
    }

    // Main back / rump
    oval(c, (cx, body_y), body_rx + 1.3, body_ry + 1.3, 0.0, INK);
    oval(c, (cx, body_y), body_rx, body_ry, 0.0, shade);
    oval(c, (cx, body_y - 1.5), body_rx - 1.4, body_ry - 2.0, 0.0, coat);
    if kind == PetKind::Cat {
        for dy in [-4.0, 1.0] {
            link(c, (cx - 5.5, body_y + dy), (cx + 5.5, body_y + dy), 1.2, shade);
        }
    }

    // Tail hanging/swishing down the center of the back!
    let t_sway = (phase * 1.1).sin() * 3.8;
    let t_root = (cx, body_y + body_ry - 3.0);
    match kind {
        PetKind::Horse => {
            link(c, t_root, (cx + t_sway, t_root.1 + 14.5), 3.9, INK);
            link(c, t_root, (cx + t_sway, t_root.1 + 14.5), 2.7, accent);
        }
        PetKind::Fox => {
            let tip = (cx + t_sway * 1.1, t_root.1 + 13.0);
            link(c, t_root, tip, 5.2, INK);
            link(c, t_root, tip, 4.0, coat);
            dot(c, tip, 3.2, accent);
        }
        PetKind::Rabbit => {
            dot(c, (t_root.0, t_root.1 + 1.0), 5.2, INK);
            dot(c, (t_root.0, t_root.1 + 1.0), 4.0, [255, 252, 246]);
        }
        _ => {
            link(c, t_root, (cx + t_sway, t_root.1 + 10.5), 2.8, INK);
            link(c, t_root, (cx + t_sway, t_root.1 + 10.5), 1.7, shade);
        }
    }
}

/// Back-view straight-up ladder climb for Chickens, Roosters, and Chicks!
fn back_view_poultry(c: &mut Canvas<'_>, kind: PetKind, phase: f32) {
    let (body, wing, comb, scale) = match kind {
        PetKind::Rooster => ([188, 96, 52], [54, 118, 96], [218, 52, 62], 0.85),
        PetKind::Chick => ([255, 206, 84], [228, 166, 52], [238, 146, 54], 0.68),
        _ => ([244, 214, 170], [192, 142, 102], [214, 68, 68], 0.82),
    };
    let stride = phase.sin();
    let cx = 44.0 + stride * 1.1;
    let cy = 56.0 + (phase * 2.0).cos() * 1.2;
    // Stepping feet
    for side in [-1.0_f32, 1.0] {
        let lift = (-stride * side).max(0.0) * 6.0 * scale;
        let fx = cx + side * 4.5 * scale;
        let fy = cy + 14.0 * scale - lift;
        link(c, (fx, cy + 5.0 * scale), (fx, fy), 1.8 * scale, [224, 138, 46]);
    }
    // Fluttering wings on sides
    for side in [-1.0_f32, 1.0] {
        let flap = (phase * 2.0).sin() * 0.25 * side;
        oval(c, (cx + side * 11.0 * scale, cy + 1.0 * scale), 4.5 * scale, 7.5 * scale, side * 0.2 + flap, INK);
        oval(c, (cx + side * 11.0 * scale, cy + 1.0 * scale), 3.4 * scale, 6.2 * scale, side * 0.2 + flap, wing);
    }
    // Round feathered body + tail
    oval(c, (cx, cy), 11.5 * scale, 12.0 * scale, 0.0, INK);
    oval(c, (cx, cy), 10.2 * scale, 10.7 * scale, 0.0, body);
    if kind != PetKind::Chick {
        oval(c, (cx, cy + 9.0 * scale), 6.2 * scale, 4.5 * scale, 0.0, INK);
        oval(c, (cx, cy + 9.0 * scale), 5.0 * scale, 3.4 * scale, 0.0, wing);
    }
    // Back of head + comb
    let hy = cy - 13.0 * scale;
    oval(c, (cx, hy), 7.8 * scale, 7.4 * scale, 0.0, INK);
    oval(c, (cx, hy), 6.6 * scale, 6.2 * scale, 0.0, body);
    if kind != PetKind::Chick {
        dot(c, (cx, hy - 7.5 * scale), 3.0 * scale, comb);
    }
}

/// Back-view vertical climb for Snow biome characters so they climb straight up the snow wall
/// instead of sliding sideways!
fn back_view_snow_climber(c: &mut Canvas<'_>, kind: PetKind, phase: f32, palette_idx: usize) {
    let stride = phase.sin();
    let bob = (phase * 2.0).cos() * 1.4;
    let cx = 44.0 + stride * 1.4;
    let cy = 51.0 + bob;
    let snow_ink = [28, 36, 54];
    let variant = palette_idx % 3;

    match kind {
        PetKind::PolarBear => {
            let (fur, shade, scarf) = match variant {
                1 => ([246, 250, 255], [198, 214, 232], Some([48, 168, 232])),
                2 => ([250, 248, 244], [208, 206, 214], Some([222, 58, 66])),
                _ => ([248, 251, 255], [202, 216, 232], None),
            };
            // Reaching front paws + pushing back paws
            for side in [-1.0_f32, 1.0] {
                let reach = stride * side * 5.8;
                let fx = cx + side * 12.5;
                let fy_front = cy - 13.5 - reach;
                let fy_back = cy + 16.5 + reach * 0.85;
                link(c, (cx + side * 8.0, cy - 6.0), (fx, fy_front), 5.2, snow_ink);
                link(c, (cx + side * 8.0, cy - 6.0), (fx, fy_front), 4.0, fur);
                link(c, (cx + side * 8.0, cy + 9.0), (fx, fy_back), 5.2, snow_ink);
                link(c, (cx + side * 8.0, cy + 9.0), (fx, fy_back), 4.0, shade);
            }
            // Big chunky bear back
            oval(c, (cx, cy + 1.0), 14.5, 16.5, 0.0, snow_ink);
            oval(c, (cx, cy + 1.0), 13.2, 15.2, 0.0, shade);
            oval(c, (cx, cy - 0.5), 11.8, 13.2, 0.0, fur);
            // Round pom-pom tail
            dot(c, (cx, cy + 14.5), 4.4, snow_ink);
            dot(c, (cx, cy + 14.5), 3.3, fur);
            // Scarf across neck
            if let Some(sc) = scarf {
                link(c, (cx - 9.0, cy - 12.0), (cx + 9.0, cy - 12.0), 3.4, snow_ink);
                link(c, (cx - 8.5, cy - 12.0), (cx + 8.5, cy - 12.0), 2.3, sc);
            }
            // Head + round bear ears pointing up
            let hy = cy - 18.5;
            dot(c, (cx - 7.5, hy - 6.5), 4.0, snow_ink);
            dot(c, (cx - 7.5, hy - 6.5), 2.9, fur);
            dot(c, (cx + 7.5, hy - 6.5), 4.0, snow_ink);
            dot(c, (cx + 7.5, hy - 6.5), 2.9, fur);
            dot(c, (cx, hy), 9.6, snow_ink);
            dot(c, (cx, hy), 8.4, fur);
        }
        PetKind::Reindeer => {
            let (coat, shade, belly) = match variant {
                1 => ([168, 128, 92], [122, 86, 58], [238, 224, 202]),
                2 => ([218, 212, 206], [166, 162, 160], [248, 248, 250]),
                _ => ([142, 92, 58], [98, 60, 36], [228, 206, 178]),
            };
            for side in [-1.0_f32, 1.0] {
                let reach = stride * side * 6.0;
                let fx = cx + side * 9.5;
                link(c, (cx + side * 6.0, cy - 7.0), (fx, cy - 15.0 - reach), 3.2, snow_ink);
                link(c, (cx + side * 6.0, cy - 7.0), (fx, cy - 15.0 - reach), 2.2, coat);
                dot(c, (fx, cy - 15.5 - reach), 2.2, snow_ink);
                link(c, (cx + side * 6.0, cy + 9.0), (fx, cy + 17.5 + reach * 0.85), 3.2, snow_ink);
                link(c, (cx + side * 6.0, cy + 9.0), (fx, cy + 17.5 + reach * 0.85), 2.2, shade);
                dot(c, (fx, cy + 18.0 + reach * 0.85), 2.2, snow_ink);
            }
            oval(c, (cx, cy + 1.0), 10.6, 15.0, 0.0, snow_ink);
            oval(c, (cx, cy + 1.0), 9.4, 13.8, 0.0, coat);
            // White rump tail
            oval(c, (cx, cy + 13.5), 4.0, 3.2, 0.0, snow_ink);
            oval(c, (cx, cy + 13.5), 3.0, 2.3, 0.0, belly);
            // Red collar
            link(c, (cx - 6.5, cy - 11.0), (cx + 6.5, cy - 11.0), 2.2, [218, 48, 56]);
            // Head + branching antlers reaching upward!
            let hy = cy - 17.5;
            let ant = [168, 134, 96];
            for side in [-1.0_f32, 1.0] {
                let r = (cx + side * 3.5, hy - 5.5);
                let m = (cx + side * 8.5, hy - 13.5);
                let t = (cx + side * 10.5, hy - 20.0);
                link(c, r, m, 2.1, snow_ink);
                link(c, m, t, 1.8, snow_ink);
                link(c, m, (m.0 - side * 4.5, m.1 - 4.0), 1.6, snow_ink);
                link(c, r, m, 1.2, ant);
                link(c, m, t, 1.0, ant);
                link(c, m, (m.0 - side * 4.5, m.1 - 4.0), 0.9, ant);
            }
            oval(c, (cx, hy), 7.6, 7.0, 0.0, snow_ink);
            oval(c, (cx, hy), 6.5, 5.9, 0.0, coat);
        }
        PetKind::ArcticFox => {
            let (fur, shade, tail_tip) = match variant {
                1 => ([218, 228, 242], [164, 180, 204], [250, 252, 255]),
                2 => ([246, 244, 240], [198, 198, 208], [156, 212, 248]),
                _ => ([248, 252, 255], [202, 218, 236], [248, 252, 255]),
            };
            for side in [-1.0_f32, 1.0] {
                let reach = stride * side * 5.2;
                let fx = cx + side * 9.0;
                link(c, (cx + side * 5.0, cy - 6.0), (fx, cy - 13.5 - reach), 3.1, snow_ink);
                link(c, (cx + side * 5.0, cy - 6.0), (fx, cy - 13.5 - reach), 2.1, fur);
                link(c, (cx + side * 5.0, cy + 7.5), (fx, cy + 15.0 + reach * 0.8), 3.1, snow_ink);
                link(c, (cx + side * 5.0, cy + 7.5), (fx, cy + 15.0 + reach * 0.8), 2.1, shade);
            }
            // Huge fluffy fox tail swishing behind!
            let tw = stride * 3.8;
            oval(c, (cx + tw, cy + 18.5), 6.8, 11.0, -tw * 0.06, snow_ink);
            oval(c, (cx + tw, cy + 18.5), 5.6, 9.8, -tw * 0.06, tail_tip);
            // Sleek body
            oval(c, (cx, cy), 9.2, 13.2, 0.0, snow_ink);
            oval(c, (cx, cy), 8.0, 12.0, 0.0, fur);
            // Head + pointed ears
            let hy = cy - 16.0;
            for side in [-1.0_f32, 1.0] {
                c.fill_triangle((cx + side * 2.5, hy - 4.0), (cx + side * 8.5, hy - 3.5), (cx + side * 7.5, hy - 13.5), snow_ink, 1.0);
                c.fill_triangle((cx + side * 3.3, hy - 4.2), (cx + side * 7.6, hy - 3.8), (cx + side * 7.0, hy - 11.8), fur, 1.0);
            }
            dot(c, (cx, hy), 8.0, snow_ink);
            dot(c, (cx, hy), 6.9, fur);
        }
        PetKind::Seal => {
            let (fur, shade, scarf) = match variant {
                1 => ([188, 198, 212], [136, 148, 166], None),
                2 => ([248, 250, 255], [204, 218, 234], Some([246, 118, 168])),
                _ => ([248, 252, 255], [206, 220, 236], None),
            };
            // Wiggling side flippers climbing up
            for side in [-1.0_f32, 1.0] {
                let reach = stride * side * 4.0;
                oval(c, (cx + side * 11.5, cy - 5.5 - reach), 5.8, 3.2, side * 0.35, snow_ink);
                oval(c, (cx + side * 11.5, cy - 5.5 - reach), 4.6, 2.2, side * 0.35, fur);
            }
            // Tail flippers at bottom
            for side in [-1.0_f32, 1.0] {
                oval(c, (cx + side * 4.5, cy + 18.0), 4.2, 6.2, side * 0.28, snow_ink);
                oval(c, (cx + side * 4.5, cy + 18.0), 3.1, 5.1, side * 0.28, shade);
            }
            oval(c, (cx, cy + 1.0), 10.8, 15.8, 0.0, snow_ink);
            oval(c, (cx, cy + 1.0), 9.6, 14.6, 0.0, fur);
            if let Some(sc) = scarf {
                link(c, (cx - 7.5, cy - 10.5), (cx + 7.5, cy - 10.5), 2.5, sc);
            }
            dot(c, (cx, cy - 15.5), 8.6, snow_ink);
            dot(c, (cx, cy - 15.5), 7.5, fur);
        }
        PetKind::Penguin => {
            let (back, back_hi, scarf) = match variant {
                1 => ([42, 54, 76], [74, 92, 122], Some([228, 56, 62])),
                2 => ([54, 72, 98], [94, 118, 152], Some([64, 184, 232])),
                _ => ([32, 36, 48], [64, 70, 88], None),
            };
            for side in [-1.0_f32, 1.0] {
                let lift = (-stride * side).max(0.0) * 5.0;
                oval(c, (cx + side * 5.5, cy + 16.5 - lift), 4.2, 2.8, 0.0, snow_ink);
                oval(c, (cx + side * 5.5, cy + 16.5 - lift), 3.1, 2.0, 0.0, [248, 148, 36]);
                let flap = stride * side * 0.3;
                oval(c, (cx + side * 12.5, cy - 1.5), 4.2, 9.2, side * 0.25 + flap, snow_ink);
                oval(c, (cx + side * 12.5, cy - 1.5), 3.1, 8.0, side * 0.25 + flap, back_hi);
            }
            oval(c, (cx, cy), 12.2, 15.0, 0.0, snow_ink);
            oval(c, (cx, cy), 11.0, 13.8, 0.0, back);
            if let Some(sc) = scarf {
                link(c, (cx - 8.5, cy - 10.5), (cx + 8.5, cy - 10.5), 2.8, snow_ink);
                link(c, (cx - 8.0, cy - 10.5), (cx + 8.0, cy - 10.5), 1.9, sc);
            }
            dot(c, (cx, cy - 15.5), 9.6, snow_ink);
            dot(c, (cx, cy - 15.5), 8.4, back);
        }
        PetKind::Bigfoot => {
            let (fur, shade, face) = match variant {
                1 => ([122, 86, 62], [82, 54, 38], [168, 128, 98]),
                2 => ([188, 206, 224], [134, 154, 178], [132, 156, 186]),
                _ => ([238, 246, 254], [178, 204, 228], [142, 174, 208]),
            };
            for side in [-1.0_f32, 1.0] {
                let reach = stride * side * 6.5;
                let hx = cx + side * 14.0;
                let hy = cy - 14.5 - reach;
                link(c, (cx + side * 9.5, cy - 7.0), (hx, hy), 5.0, snow_ink);
                link(c, (cx + side * 9.5, cy - 7.0), (hx, hy), 3.8, fur);
                dot(c, (hx, hy), 3.2, face);
                let fy = cy + 16.5 + reach * 0.85;
                link(c, (cx + side * 6.0, cy + 9.0), (cx + side * 8.0, fy), 5.2, snow_ink);
                link(c, (cx + side * 6.0, cy + 9.0), (cx + side * 8.0, fy), 4.0, shade);
                oval(c, (cx + side * 8.0, fy + 1.5), 5.6, 3.0, 0.0, face);
            }
            oval(c, (cx, cy), 14.2, 14.0, 0.0, snow_ink);
            oval(c, (cx, cy), 13.0, 12.8, 0.0, fur);
            let hy = cy - 16.0;
            dot(c, (cx, hy), 10.6, snow_ink);
            dot(c, (cx, hy), 9.4, fur);
            c.fill_triangle((cx - 4.5, hy - 8.5), (cx + 4.5, hy - 8.5), (cx, hy - 15.5), snow_ink, 1.0);
            c.fill_triangle((cx - 3.4, hy - 8.3), (cx + 3.4, hy - 8.3), (cx, hy - 14.0), fur, 1.0);
        }
        PetKind::Snowman => {
            let (scarf, hat, hat_band) = match variant {
                1 => ([56, 182, 242], [46, 112, 198], [255, 224, 92]),
                2 => ([64, 192, 112], [218, 48, 56], [248, 250, 255]),
                _ => ([226, 54, 58], [38, 42, 56], [226, 54, 58]),
            };
            let wood = [118, 76, 44];
            for side in [-1.0_f32, 1.0] {
                let reach = stride * side * 5.5;
                link(c, (cx + side * 8.0, cy - 4.0), (cx + side * 17.5, cy - 12.5 - reach), 2.1, snow_ink);
                link(c, (cx + side * 8.0, cy - 4.0), (cx + side * 17.5, cy - 12.5 - reach), 1.3, wood);
            }
            dot(c, (cx, cy + 12.0), 11.8, snow_ink);
            dot(c, (cx, cy + 12.0), 10.6, [246, 251, 255]);
            dot(c, (cx, cy - 2.5), 9.8, snow_ink);
            dot(c, (cx, cy - 2.5), 8.6, [248, 252, 255]);
            link(c, (cx - 7.5, cy - 10.0), (cx + 7.5, cy - 10.0), 2.8, snow_ink);
            link(c, (cx - 7.0, cy - 10.0), (cx + 7.0, cy - 10.0), 1.9, scarf);
            let hy = cy - 16.0;
            dot(c, (cx, hy), 8.0, snow_ink);
            dot(c, (cx, hy), 6.9, [248, 252, 255]);
            link(c, (cx - 8.2, hy - 6.8), (cx + 8.2, hy - 6.8), 2.0, snow_ink);
            link(c, (cx - 7.6, hy - 6.8), (cx + 7.6, hy - 6.8), 1.2, hat);
            link(c, (cx, hy - 8.0), (cx, hy - 14.5), 5.6, snow_ink);
            link(c, (cx, hy - 8.0), (cx, hy - 14.2), 4.5, hat);
            link(c, (cx - 4.4, hy - 8.6), (cx + 4.4, hy - 8.6), 1.2, hat_band);
        }
        _ => {}
    }
}

/// Back-view vertical climb for Beach characters scaling the golden sand dunes!
fn back_view_beach_climber(c: &mut Canvas<'_>, kind: PetKind, phase: f32, palette_idx: usize) {
    let stride = phase.sin();
    let bob = (phase * 2.0).cos() * 1.4;
    let cx = 44.0 + stride * 1.4;
    let cy = 51.0 + bob;
    let ink = [38, 32, 34];
    let variant = palette_idx % 3;

    match kind {
        PetKind::Crab => {
            let (shell, shade) = match variant {
                1 => ([246, 134, 48], [194, 86, 26]),
                2 => ([64, 188, 198], [38, 132, 146]),
                _ => ([232, 68, 56], [176, 38, 34]),
            };
            for side in [-1.0_f32, 1.0] {
                for i in 0..3 {
                    let s = stride * if (i % 2 == 0) == (side > 0.0) { 1.0 } else { -1.0 };
                    let ly = cy - 4.0 + i as f32 * 5.5;
                    let tip = (cx + side * 19.5, ly - 3.5 + s * 3.5);
                    link(c, (cx + side * 10.0, ly), tip, 2.5, ink);
                    link(c, (cx + side * 10.0, ly), tip, 1.6, shell);
                }
                let claw_y = cy - 16.0 - stride * side * 3.5;
                link(c, (cx + side * 9.0, cy - 6.0), (cx + side * 14.0, claw_y), 3.0, ink);
                link(c, (cx + side * 9.0, cy - 6.0), (cx + side * 14.0, claw_y), 2.0, shell);
                oval(c, (cx + side * 14.5, claw_y - 4.0), 5.2, 3.6, side * -0.4, ink);
                oval(c, (cx + side * 14.5, claw_y - 4.0), 4.0, 2.6, side * -0.4, shell);
            }
            oval(c, (cx, cy), 14.0, 10.5, 0.0, ink);
            oval(c, (cx, cy), 12.8, 9.3, 0.0, shade);
            oval(c, (cx, cy - 1.0), 11.4, 7.6, 0.0, shell);
        }
        PetKind::SeaTurtle => {
            let (skin, shell, shell_hi) = match variant {
                1 => ([152, 198, 108], [164, 118, 56], [218, 174, 96]),
                2 => ([92, 196, 186], [38, 118, 128], [76, 172, 182]),
                _ => ([116, 194, 112], [56, 124, 68], [98, 174, 98]),
            };
            for side in [-1.0_f32, 1.0] {
                let reach = stride * side * 5.0;
                oval(c, (cx + side * 14.5, cy - 8.5 - reach), 7.0, 3.8, side * 0.45, ink);
                oval(c, (cx + side * 14.5, cy - 8.5 - reach), 5.8, 2.8, side * 0.45, skin);
                oval(c, (cx + side * 11.5, cy + 13.0 + reach * 0.8), 5.5, 3.2, side * -0.4, ink);
                oval(c, (cx + side * 11.5, cy + 13.0 + reach * 0.8), 4.4, 2.3, side * -0.4, skin);
            }
            oval(c, (cx, cy - 17.0), 6.2, 6.8, 0.0, ink);
            oval(c, (cx, cy - 17.0), 5.1, 5.7, 0.0, skin);
            oval(c, (cx, cy + 1.0), 12.8, 15.6, 0.0, ink);
            oval(c, (cx, cy + 1.0), 11.6, 14.4, 0.0, shell);
            oval(c, (cx, cy - 3.5), 6.0, 4.6, 0.0, shell_hi);
            oval(c, (cx, cy + 5.0), 6.2, 4.6, 0.0, shell_hi);
        }
        PetKind::Starfish => {
            let (col, hi) = match variant {
                1 => ([252, 134, 62], [255, 186, 108]),
                2 => ([182, 104, 224], [218, 152, 248]),
                _ => ([248, 104, 134], [255, 156, 178]),
            };
            let rot = stride * 0.22;
            for pass in 0..2 {
                for i in 0..5 {
                    let a = -std::f32::consts::FRAC_PI_2 + i as f32 * (std::f32::consts::TAU / 5.0) + rot;
                    let tip = (cx + a.cos() * 15.5, cy + a.sin() * 15.5);
                    link(c, (cx, cy), tip, if pass == 0 { 5.8 } else { 4.6 }, if pass == 0 { ink } else { col });
                }
            }
            dot(c, (cx, cy), 7.8, hi);
        }
        PetKind::HermitCrab => {
            let (shell, stripe, crab) = match variant {
                1 => ([242, 206, 152], [186, 114, 62], [238, 112, 62]),
                2 => ([214, 178, 228], [142, 92, 168], [248, 138, 92]),
                _ => ([246, 228, 198], [224, 112, 96], [236, 78, 58]),
            };
            for side in [-1.0_f32, 1.0] {
                let reach = stride * side * 4.5;
                link(c, (cx + side * 8.0, cy - 8.0), (cx + side * 14.5, cy - 16.5 - reach), 2.5, ink);
                link(c, (cx + side * 8.0, cy - 8.0), (cx + side * 14.5, cy - 16.5 - reach), 1.6, crab);
            }
            dot(c, (cx, cy + 12.0), 7.2, ink);
            dot(c, (cx, cy + 12.0), 6.0, stripe);
            dot(c, (cx, cy + 3.0), 11.2, ink);
            dot(c, (cx, cy + 3.0), 10.0, shell);
            oval(c, (cx, cy - 6.0), 10.4, 9.2, 0.0, ink);
            oval(c, (cx, cy - 6.0), 9.2, 8.0, 0.0, shell);
            link(c, (cx - 8.0, cy + 2.0), (cx + 8.0, cy + 2.0), 1.8, stripe);
        }
        PetKind::Flamingo => {
            let (pink, wing) = match variant {
                1 => ([255, 146, 178], [236, 92, 136]),
                2 => ([252, 126, 98], [228, 78, 56]),
                _ => ([248, 102, 148], [218, 64, 114]),
            };
            for side in [-1.0_f32, 1.0] {
                let lift = (-stride * side).max(0.0) * 6.0;
                link(c, (cx + side * 4.0, cy + 8.0), (cx + side * 4.5, cy + 22.0 - lift), 2.2, ink);
                link(c, (cx + side * 4.0, cy + 8.0), (cx + side * 4.5, cy + 22.0 - lift), 1.3, [232, 118, 142]);
            }
            oval(c, (cx, cy), 10.2, 12.5, 0.0, ink);
            oval(c, (cx, cy), 9.0, 11.3, 0.0, pink);
            oval(c, (cx, cy + 1.5), 7.2, 7.6, 0.0, wing);
            link(c, (cx, cy - 10.0), (cx, cy - 23.0), 3.0, ink);
            link(c, (cx, cy - 10.0), (cx, cy - 23.0), 2.0, pink);
            dot(c, (cx, cy - 25.0), 5.6, ink);
            dot(c, (cx, cy - 25.0), 4.6, pink);
        }
        PetKind::BeachDog => {
            let (fur, shade, lei) = match variant {
                1 => ([242, 214, 152], [198, 162, 98], [76, 212, 228]),
                2 => ([188, 134, 88], [138, 92, 56], [255, 218, 68]),
                _ => ([238, 158, 76], [192, 114, 46], [255, 102, 152]),
            };
            for side in [-1.0_f32, 1.0] {
                let reach = stride * side * 5.0;
                let fx = cx + side * 9.5;
                link(c, (cx + side * 6.0, cy - 6.0), (fx, cy - 13.5 - reach), 3.6, ink);
                link(c, (cx + side * 6.0, cy - 6.0), (fx, cy - 13.5 - reach), 2.6, fur);
                link(c, (cx + side * 6.0, cy + 8.0), (fx, cy + 15.5 + reach * 0.8), 3.6, ink);
                link(c, (cx + side * 6.0, cy + 8.0), (fx, cy + 15.5 + reach * 0.8), 2.6, shade);
            }
            oval(c, (cx, cy + 1.0), 10.2, 13.6, 0.0, ink);
            oval(c, (cx, cy + 1.0), 9.0, 12.4, 0.0, fur);
            dot(c, (cx, cy + 13.5), 3.8, ink);
            dot(c, (cx, cy + 13.5), 2.8, fur);
            link(c, (cx - 7.5, cy - 10.5), (cx + 7.5, cy - 10.5), 2.5, lei);
            let hy = cy - 16.5;
            for side in [-1.0_f32, 1.0] {
                c.fill_triangle((cx + side * 2.5, hy - 4.0), (cx + side * 9.0, hy - 3.5), (cx + side * 7.8, hy - 14.5), ink, 1.0);
                c.fill_triangle((cx + side * 3.3, hy - 4.2), (cx + side * 8.0, hy - 3.8), (cx + side * 7.2, hy - 12.6), fur, 1.0);
            }
            dot(c, (cx, hy), 8.6, ink);
            dot(c, (cx, hy), 7.5, fur);
        }
        _ => {}
    }
}
